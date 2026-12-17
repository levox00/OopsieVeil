//! Windows' AppsFolder exposes installed desktop and packaged app entries.
//! Enumerate them on a dedicated COM thread. Never launch their targets.
use std::collections::BTreeSet;
use veil_dummy::policy;
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::*,
        Storage::EnhancedStorage::PKEY_Link_TargetParsingPath,
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        UI::Shell::*,
    },
    core::{Interface, Result},
};

pub struct Entry {
    pub key: String,
    pub name: String,
    pub likely_game: bool,
    pub icon: Option<(u32, u32, Vec<u8>)>,
}

pub fn discover(batch: impl FnMut(Vec<Entry>) -> bool) -> Result<()> {
    // SAFETY: this worker owns the apartment and releases all COM objects
    // inside enumerate before balancing the successful initialization.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let entries = enumerate(batch);
    unsafe { CoUninitialize() };
    entries
}

fn enumerate(mut batch: impl FnMut(Vec<Entry>) -> bool) -> Result<()> {
    // SAFETY: the shell returns owned interfaces in this worker's apartment.
    let folder: IShellItem =
        unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)? };
    let items: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems)? };
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    loop {
        let mut slot = [None];
        // SAFETY: one output slot, fetched count optional for a single item.
        unsafe { items.Next(&mut slot, None)? };
        let Some(item) = slot[0].take() else { break };
        let Some(name) = display_name(&item, SIGDN_NORMALDISPLAY) else {
            continue;
        };
        let Some(id) = display_name(&item, SIGDN_DESKTOPABSOLUTEPARSING) else {
            continue;
        };
        let key = policy::key(&id);
        if !seen.insert(key.clone()) {
            continue;
        }
        let likely_game =
            game_hint(&name, &id) || target_path(&item).is_some_and(|path| game_hint("", &path));
        entries.push((key, name, item, likely_game));
    }
    entries.sort_by_cached_key(|(_, name, ..)| name.to_lowercase());
    // Send the first screen immediately, then amortize redraws over larger batches.
    let mut group = Vec::new();
    let mut limit = 12;
    for (key, name, item, likely_game) in entries {
        group.push(Entry {
            key,
            name,
            likely_game,
            icon: app_icon(&item),
        });
        if group.len() == limit {
            if !batch(std::mem::take(&mut group)) {
                return Ok(());
            }
            limit = 32;
        }
    }
    if !group.is_empty() {
        batch(group);
    }
    Ok(())
}

fn display_name(item: &IShellItem, which: SIGDN) -> Option<String> {
    // SAFETY: GetDisplayName allocates a terminated string using the COM allocator.
    unsafe {
        let ptr = item.GetDisplayName(which).ok()?;
        let name = ptr.to_string().ok();
        CoTaskMemFree(Some(ptr.0.cast()));
        name.filter(|s| !s.trim().is_empty())
    }
}

// An optional label only. Every application starts off regardless of detection.
// Read the Shell metadata, never open the target, query processes or save paths.
fn target_path(item: &IShellItem) -> Option<String> {
    let details = item.cast::<IShellItem2>().ok()?;
    // SAFETY: the shell returns a COM-allocated, terminated string on success.
    unsafe {
        let path = details.GetString(&PKEY_Link_TargetParsingPath).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0.cast()));
        text
    }
}

fn game_hint(name: &str, location: &str) -> bool {
    let path = location.to_ascii_lowercase().replace('\\', "/");
    let title = name.trim().to_ascii_lowercase();
    let steam_id = path
        .rsplit('/')
        .next()
        .unwrap_or("")
        .strip_prefix("valve.steam.");
    steam_id.is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        || [
            "steam://rungameid/",
            "steam://run/",
            "com.epicgames.launcher://apps/",
            "/steamapps/common/",
            "/xboxgames/",
            "/gog games/",
            "/riot games/",
            "/epic games/",
            "/ubisoft game launcher/games/",
            "/ea games/",
            "microsoft.minecraft",
            "microsoft.microsoftsolitairecollection",
        ]
        .iter()
        .any(|marker| path.contains(marker))
        || matches!(
            title.as_str(),
            "minecraft"
                | "minecraft launcher"
                | "fortnite"
                | "valorant"
                | "league of legends"
                | "counter-strike 2"
                | "roblox player"
                | "rocket league"
                | "overwatch 2"
                | "world of warcraft"
                | "apex legends"
        )
}

fn app_icon(item: &IShellItem) -> Option<(u32, u32, Vec<u8>)> {
    let factory = item.cast::<IShellItemImageFactory>().ok()?;
    // SAFETY: GetImage transfers ownership of one bitmap. No handle or COM
    // interface crosses into the UI thread, only a bounded copy of its pixels.
    unsafe {
        let bitmap = factory
            .GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_ICONONLY)
            .ok()?;
        let image = copy_bitmap(bitmap);
        let _ = DeleteObject(bitmap.into());
        image
    }
}

fn copy_bitmap(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = BITMAP::default();
    let bytes = size_of::<BITMAP>() as i32;
    // SAFETY: info has the exact size requested and the handle is still owned.
    if unsafe { GetObjectW(bitmap.into(), bytes, Some((&raw mut info).cast())) } != bytes {
        return None;
    }
    let (w, h) = (info.bmWidth, info.bmHeight);
    if !(1..=256).contains(&w) || !(1..=256).contains(&h) {
        return None;
    }
    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut data = vec![0u8; (w * h * 4) as usize];
    // SAFETY: 32-bit top-down DIB rows have exactly 4*w bytes. We request h rows
    // and release the temporary DC even if conversion fails.
    let rows = unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let count = GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            Some(data.as_mut_ptr().cast()),
            &mut header,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        count
    };
    if rows != h || !data.iter().any(|b| *b != 0) {
        return None;
    }
    let opaque = data.iter().skip(3).step_by(4).all(|a| *a == 0);
    for p in data.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        if opaque {
            p[3] = 255;
        }
    }
    Some((w as u32, h as u32, data))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn game_hints_are_independent_of_app_activation() {
        for (name, id) in [
            ("Example", "Valve.Steam.12345"),
            ("Example", r"D:\Games\SteamApps\Common\Example\game.exe"),
            ("Example", "com.epicgames.launcher://apps/example"),
            ("Example", r"D:\XboxGames\Example\Content\example.exe"),
            ("Example", "Microsoft.MinecraftUWP_8wekyb3d8bbwe!App"),
            ("VALORANT", ""),
        ] {
            assert!(game_hint(name, id));
        }
        for (name, id) in [
            ("Steam", "Valve.Steam.Client"),
            ("Game Bar", "Microsoft.XboxGamingOverlay"),
            ("Writer", r"C:\GamesNotes\writer.exe"),
            ("GameMaker", ""),
        ] {
            assert!(!game_hint(name, id));
        }
    }
}
