//! Windows owns source selection and draws its normal capture indicator.
//! No process handles, automatic window discovery or capture on startup.
use super::live::Feed;
use rune::{WindowHandle, raw_window_handle::RawWindowHandle};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use windows::{
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::{
            Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCapturePicker,
            GraphicsCaptureSession,
        },
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        Imaging::{BitmapAlphaMode, SoftwareBitmap},
    },
    Media::Ocr::OcrEngine,
    Win32::{
        Foundation::HWND,
        Graphics::{Direct3D::D3D_DRIVER_TYPE_HARDWARE, Direct3D11::*, Dxgi::IDXGIDevice},
        System::{
            Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
            WinRT::{
                Direct3D11::CreateDirect3D11DeviceFromDXGIDevice, RO_INIT_MULTITHREADED,
                RoInitialize, RoUninitialize,
            },
        },
        UI::Shell::{
            FOS_DONTADDTORECENT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog,
            IFileOpenDialog, IInitializeWithWindow, SIGDN_FILESYSPATH,
        },
    },
    core::{Interface, Result, w},
};

pub type Picker = windows_future::IAsyncOperation<GraphicsCaptureItem>;
pub enum Selection {
    Window(Picker),
    File(PathBuf),
}

/// Called on the UI thread, only in response to a button press.
pub fn pick(handle: &WindowHandle, file: bool) -> Option<Selection> {
    if rune::is_headless() {
        return None;
    }
    handle
        .with_raw_handle(|raw| {
            let RawWindowHandle::Win32(win) = raw.as_raw() else {
                return None;
            };
            let hwnd = HWND(win.hwnd.get() as *mut _);
            if file {
                return choose_file(hwnd).ok().map(Selection::File);
            }
            if !GraphicsCaptureSession::IsSupported().ok()? {
                return None;
            }
            let picker = GraphicsCapturePicker::new().ok()?;
            let init = picker.cast::<IInitializeWithWindow>().ok()?;
            // SAFETY: Rune lends the live top-level owner only for this callback.
            unsafe {
                init.Initialize(hwnd).ok()?;
            }
            Some(Selection::Window(picker.PickSingleItemAsync().ok()?))
        })
        .ok()
        .flatten()
}

fn choose_file(hwnd: HWND) -> Result<PathBuf> {
    // SAFETY: synchronous native dialog on the owner thread. The Shell allocates
    // the selected path with CoTaskMemAlloc. Do not retain native handles.
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetTitle(w!("Watch one local UTF-8 file (.txt, .md, .csv or .log)"))?;
        dialog.SetOptions(
            dialog.GetOptions()? | FOS_DONTADDTORECENT | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST,
        )?;
        dialog.Show(Some(hwnd))?;
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let value = PathBuf::from(path.to_hstring().to_os_string());
        CoTaskMemFree(Some(path.0.cast()));
        Ok(value)
    }
}

struct Apartment;
impl Apartment {
    fn enter() -> Result<Self> {
        // SAFETY: a dedicated worker with no other apartment initialization.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: balance this thread's successful RoInitialize.
        unsafe {
            RoUninitialize();
        }
    }
}

fn device() -> Result<IDirect3DDevice> {
    let mut device = None;
    // SAFETY: D3D owns all returned COM references. No shared raw memory.
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
        let dxgi: IDXGIDevice = device.ok_or_else(windows::core::Error::empty)?.cast()?;
        CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()
    }
}

fn recognize(engine: &OcrEngine, bitmap: &SoftwareBitmap) -> Result<String> {
    // Small UI fonts are frequently lost at 1x. Keep the resample bounded
    // and in memory. An unavailable transform must not expose raw pixels.
    let width = bitmap.PixelWidth()? as u32;
    let height = bitmap.PixelHeight()? as u32;
    let max = OcrEngine::MaxImageDimension()?;
    let scaled = if width <= 1100 && height <= 850 && width * 2 <= max && height * 2 <= max {
        enlarge(bitmap, width * 2, height * 2).ok()
    } else {
        None
    };
    // OcrResult.Text flattens rows. Preserve boundaries so a password
    // label suppresses its own line rather than the entire window.
    let result = engine
        .RecognizeAsync(scaled.as_ref().unwrap_or(bitmap))?
        .join()?;
    let lines = result.Lines()?;
    let mut text = String::new();
    for i in 0..lines.Size()? {
        text.push_str(&lines.GetAt(i)?.Text()?.to_string());
        text.push('\n');
    }
    Ok(text)
}

fn enlarge(bitmap: &SoftwareBitmap, width: u32, height: u32) -> Result<SoftwareBitmap> {
    use windows::{
        Graphics::Imaging::{BitmapDecoder, BitmapEncoder, BitmapInterpolationMode},
        Storage::Streams::InMemoryRandomAccessStream,
    };
    let stream = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::BmpEncoderId()?, &stream)?.join()?;
    encoder.SetSoftwareBitmap(bitmap)?;
    let transform = encoder.BitmapTransform()?;
    transform.SetScaledWidth(width)?;
    transform.SetScaledHeight(height)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Cubic)?;
    encoder.FlushAsync()?.join()?;
    stream.Seek(0)?;
    BitmapDecoder::CreateAsync(&stream)?
        .join()?
        .GetSoftwareBitmapAsync()?
        .join()
}

pub fn watch(item: GraphicsCaptureItem, feed: &Feed) -> Result<()> {
    let _apartment = Apartment::enter()?;
    if feed.stopped() {
        return Ok(());
    }
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let limit = OcrEngine::MaxImageDimension()? as i32;
    let valid = |s: windows::Graphics::SizeInt32| {
        s.Width > 0 && s.Height > 0 && s.Width <= limit && s.Height <= limit
    };
    let mut size = item.Size()?;
    if !valid(size) {
        return Err(windows::core::Error::empty());
    }
    let device = device()?;
    let format = DirectXPixelFormat::B8G8R8A8UIntNormalized;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, format, 1, size)?;
    let session = pool.CreateCaptureSession(&item)?;
    let closed = Arc::new(AtomicBool::new(false));
    let end = closed.clone();
    let token = item.Closed(&TypedEventHandler::new(move |_, _| {
        end.store(true, Ordering::Release);
        Ok(())
    }))?;
    let mut run = || -> Result<()> {
        session.StartCapture()?;
        feed.message("Waiting for readable text…");
        while !feed.stopped() && !closed.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(300));
            if feed.stopped() {
                break;
            }
            let frame = match pool.TryGetNextFrame() {
                Ok(frame) => frame,
                Err(error) if error.code() == windows::core::Error::empty().code() => continue,
                Err(error) => return Err(error),
            };
            let next = frame.ContentSize()?;
            if !valid(next) {
                return Err(windows::core::Error::empty());
            }
            if next != size {
                frame.Close()?;
                feed.message("Resizing…");
                pool.Recreate(&device, format, 1, next)?;
                size = next;
                continue;
            }
            let image = SoftwareBitmap::CreateCopyWithAlphaFromSurfaceAsync(
                &frame.Surface()?,
                BitmapAlphaMode::Ignore,
            )?
            .join()?;
            frame.Close()?;
            let text = recognize(&engine, &image)?;
            image.Close()?;
            if !closed.load(Ordering::Acquire) {
                feed.update(&text);
            }
        }
        Ok(())
    };
    let result = run();
    let _ = item.RemoveClosed(token);
    let _ = session.Close();
    let _ = pool.Close();
    let _ = device.Close();
    result
}

// Decode an explicitly supplied synthetic screenshot to exercise the same
// engine and projection without opening a picker or capturing a desktop.
pub fn check_image(png: &[u8], email: bool) -> Result<bool> {
    use windows::{
        Graphics::Imaging::BitmapDecoder,
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };
    let _apartment = Apartment::enter()?;
    let _device = device()?;
    let writer = DataWriter::new()?;
    writer.WriteBytes(png)?;
    let stream = InMemoryRandomAccessStream::new()?;
    stream.WriteAsync(&writer.DetachBuffer()?)?.join()?;
    stream.Seek(0)?;
    let image = BitmapDecoder::CreateAsync(&stream)?
        .join()?
        .GetSoftwareBitmapAsync()?
        .join()?;
    let text = recognize(&OcrEngine::TryCreateFromUserProfileLanguages()?, &image)?;
    let Some(dll) = super::Plugin::open() else {
        return Ok(false);
    };
    if email {
        use super::modes::{Kind, Mode, Modes};
        let mut modes = Modes::default();
        for kind in [Kind::Random, Kind::Placeholder, Kind::Custom] {
            modes[0] = Mode {
                kind,
                alias: if kind == Kind::Custom {
                    "Presenter".into()
                } else {
                    String::new()
                },
            };
            let values = super::fields::project(&text, &dll, veil_bridge::REPLACE_ALL, 42, &modes);
            if !values.iter().any(|v| {
                v.category == 0
                    && !v.original
                    && !text.contains(&v.text)
                    && match kind {
                        Kind::Random => v.text.ends_with("@example.invalid"),
                        Kind::Custom => v.text == "Presenter",
                        Kind::Placeholder => v.text == "[EMAIL REDACTED]",
                    }
            }) {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    let fields = super::fields::project(
        &text,
        &dll,
        veil_bridge::REPLACE_ALL,
        42,
        &Default::default(),
    );
    Ok(fields
        .iter()
        .any(|v| v.category == 2 && !v.original && !text.contains(&v.text)))
}
