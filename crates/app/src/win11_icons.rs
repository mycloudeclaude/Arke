//! Windows 11's own icons (this fork): the folder, the known folders, drives, the phone,
//! OneDrive, a plain file and a zip, as File Explorer draws them. Multi-colored, so they are PNGs
//! (like Arke's mark, `brand.rs`) rather than one-color SVG masks, each at 32, 64, 128 and 256 px;
//! the size nearest above what is drawn (at 2x for small icons) is used, so a picture is never
//! scaled up much.

use std::sync::{Arc, LazyLock};

use gpui::{AnyElement, Image, ImageFormat, IntoElement, Pixels, Styled, img};

use crate::assets::Icon;

/// One of the icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Win11 {
    FolderEmpty,
    FolderFull,
    File,
    Zip,
    Desktop,
    Downloads,
    Documents,
    Pictures,
    Music,
    Videos,
    Drive,
    Phone,
    OneDrive,
    /// A library (`.dll`): the page with gears.
    Dll,
    /// `.ini`: Notepad's settings page.
    Ini,
    /// `.txt`: Notepad's text page.
    Txt,
    /// A picture file (no thumbnail yet): the page with a picture.
    ImageFile,
}

type Sizes = [Arc<Image>; 4];

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

macro_rules! sizes {
    ($name:literal) => {
        LazyLock::new(|| {
            [
                png(include_bytes!(concat!("../assets/win11/", $name, "-32.png"))),
                png(include_bytes!(concat!("../assets/win11/", $name, "-64.png"))),
                png(include_bytes!(concat!("../assets/win11/", $name, "-128.png"))),
                png(include_bytes!(concat!("../assets/win11/", $name, "-256.png"))),
            ]
        })
    };
}

static FOLDER_EMPTY: LazyLock<Sizes> = sizes!("folder-empty");
static FOLDER_FULL: LazyLock<Sizes> = sizes!("folder-full");
static FILE: LazyLock<Sizes> = sizes!("file");
static ZIP: LazyLock<Sizes> = sizes!("zip");
static DESKTOP: LazyLock<Sizes> = sizes!("desktop");
static DOWNLOADS: LazyLock<Sizes> = sizes!("downloads");
static DOCUMENTS: LazyLock<Sizes> = sizes!("documents");
static PICTURES: LazyLock<Sizes> = sizes!("pictures");
static MUSIC: LazyLock<Sizes> = sizes!("music");
static VIDEOS: LazyLock<Sizes> = sizes!("videos");
static DRIVE: LazyLock<Sizes> = sizes!("drive");
static PHONE: LazyLock<Sizes> = sizes!("phone");
static ONEDRIVE: LazyLock<Sizes> = sizes!("onedrive");
static DLL: LazyLock<Sizes> = sizes!("dll");
static INI: LazyLock<Sizes> = sizes!("ini");
static TXT: LazyLock<Sizes> = sizes!("txt");
static IMAGE_FILE: LazyLock<Sizes> = sizes!("image");

impl Win11 {
    fn sizes(self) -> &'static Sizes {
        match self {
            Self::FolderEmpty => &FOLDER_EMPTY,
            Self::FolderFull => &FOLDER_FULL,
            Self::File => &FILE,
            Self::Zip => &ZIP,
            Self::Desktop => &DESKTOP,
            Self::Downloads => &DOWNLOADS,
            Self::Documents => &DOCUMENTS,
            Self::Pictures => &PICTURES,
            Self::Music => &MUSIC,
            Self::Videos => &VIDEOS,
            Self::Drive => &DRIVE,
            Self::Phone => &PHONE,
            Self::OneDrive => &ONEDRIVE,
            Self::Dll => &DLL,
            Self::Ini => &INI,
            Self::Txt => &TXT,
            Self::ImageFile => &IMAGE_FILE,
        }
    }

    /// The icon of a place Arke draws with `icon` (the sidebar, Home, the tree), when Windows 11
    /// has its own for it.
    pub(crate) const fn for_place(icon: Icon) -> Option<Self> {
        Some(match icon {
            Icon::KfDesktop => Self::Desktop,
            Icon::KfDownload => Self::Downloads,
            Icon::KfDocuments => Self::Documents,
            Icon::KfPictures => Self::Pictures,
            Icon::KfMusic => Self::Music,
            Icon::KfVideos => Self::Videos,
            Icon::Drive => Self::Drive,
            Icon::Phone => Self::Phone,
            Icon::Cloud => Self::OneDrive,
            _ => return None,
        })
    }

    /// The icon of a file named `name` when Windows 11's own is known for it, by its extension
    /// (only the ones checked against File Explorer; the rest keep Arke's).
    pub(crate) fn for_file(name: &str, kind: arke_core::filetype::FileKind) -> Option<Self> {
        let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        match ext.as_deref() {
            Some("dll") => return Some(Self::Dll),
            Some("ini") => return Some(Self::Ini),
            Some("txt") => return Some(Self::Txt),
            _ => {}
        }
        match kind {
            arke_core::filetype::FileKind::Image => Some(Self::ImageFile),
            _ => None,
        }
    }

    /// The icon drawn `size` square.
    pub(crate) fn element(self, size: Pixels) -> AnyElement {
        let wanted = f32::from(size) * 2.;
        let at = if wanted <= 40. {
            0
        } else if wanted <= 80. {
            1
        } else if wanted <= 160. {
            2
        } else {
            3
        };
        img(self.sizes()[at].clone())
            .size(size)
            .flex_none()
            .into_any_element()
    }
}
