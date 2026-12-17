use libloading::os::windows::{LOAD_LIBRARY_SEARCH_SYSTEM32, Library};
use veil_bridge::{ABI, Filter, Version};

pub const VALUES: [&str; 7] = [
    "mira@example.invalid",
    "synthetic-only",
    "192.0.2.7",
    "2001:db8::1",
    "0x0123456789abcdef0123456789abcdef01234567",
    "02:00:00:ab:cd:ef",
    "01234567-89ab-4cde-8012-3456789abcde",
];
pub struct Plugin {
    pub render: Filter,
    _library: Library,
}

impl Plugin {
    pub fn open() -> Option<Self> {
        let path = std::env::current_exe()
            .ok()?
            .with_file_name("veil_runtime.dll");
        // SAFETY: this test host and the matching DLL must be built and kept
        // together in a trusted directory. No user paths or PATH search.
        // The library stays alive until after the final synchronous call.
        unsafe {
            let lib = Library::load_with_flags(path, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let version = *lib.get::<Version>(b"veil_version\0").ok()?;
            if version() != ABI {
                return None;
            }
            let render = *lib.get::<Filter>(b"veil_filter_v1\0").ok()?;
            Some(Self {
                render,
                _library: lib,
            })
        }
    }
}
