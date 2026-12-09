#![cfg_attr(false, no_std)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![warn(unused_imports)]

//! A tiny crate related to system fonts.

/// Obtain the path to a potentially usable system font.
pub fn system_font_path(cjk: bool) -> Option<&'static str> {
    const CJK_CANDIDATES: &[&str] = &[
        // Android
        r"/system/fonts/DroidSansFallback.ttf",
        r"/system/fonts/NotoSansCJK-Regular.ttc",
        r"/system/fonts/NotoSansCJK-Regular.ttf",
        // Linux — Arch
        r"/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        r"/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc",
        // Linux — Debian/Ubuntu/Mint
        r"/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        r"/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        r"/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        // Linux — Fedora/RHEL/openSUSE
        r"/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        r"/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
        // macOS
        r"/System/Library/Fonts/PingFang.ttc",
        // Windows
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simkai.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ];

    const FALLBACK_CANDIDATES: &[&str] = &[
        // Android
        r"/system/fonts/Roboto-Regular.ttf",
        // Linux — Arch
        r"/usr/share/fonts/noto/NotoSans-Regular.ttf",
        r"/usr/share/fonts/TTF/DejaVuSans.ttf",
        // Linux — Debian/Ubuntu/Mint
        r"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        r"/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        r"/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        // Linux — Fedora/RHEL/openSUSE
        r"/usr/share/fonts/dejavu/DejaVuSans.ttf",
        r"/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf",
        // Linux — Generic
        r"/usr/share/fonts/truetype/DejaVuSans.ttf",
        r"/usr/share/fonts/truetype/freefont/FreeSans.ttf",
        // macOS
        r"/System/Library/Fonts/Helvetica.ttc",
        r"/System/Library/Fonts/Supplemental/Arial.ttf",
        // Windows
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];

    cjk.then(|| CJK_CANDIDATES.iter())
        .into_iter()
        .flatten()
        .chain(FALLBACK_CANDIDATES)
        .copied()
        .find(|p| std::path::Path::new(p).exists())
}
