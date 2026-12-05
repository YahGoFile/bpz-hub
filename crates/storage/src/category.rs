use serde::{Deserialize, Serialize};

/// What kind of file something is, judged by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Video,
    Audio,
    Images,
    Archives,
    Installers,
    DiskImages,
    GameData,
    Programs,
    Documents,
    Code,
    LogsAndTemp,
    Other,
}

impl Category {
    pub const ALL: [Category; 12] = [
        Category::Video,
        Category::Audio,
        Category::Images,
        Category::Archives,
        Category::Installers,
        Category::DiskImages,
        Category::GameData,
        Category::Programs,
        Category::Documents,
        Category::Code,
        Category::LogsAndTemp,
        Category::Other,
    ];

    /// `ext` must already be lower-case and without the dot.
    pub fn from_extension(ext: Option<&str>) -> Category {
        let Some(ext) = ext else {
            return Category::Other;
        };
        match ext {
            "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "flv" | "mpg" | "mpeg"
            | "m2ts" => Category::Video,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" => Category::Audio,
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "psd" | "tif" | "tiff"
            | "raw" | "cr2" | "nef" | "dds" | "tga" => Category::Images,
            "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "zst" | "cab" => {
                Category::Archives
            }
            "msi" | "msix" | "msixbundle" | "appx" | "appxbundle" | "msp" => Category::Installers,
            "iso" | "img" | "vhd" | "vhdx" | "vmdk" | "wim" | "esd" | "qcow2" => {
                Category::DiskImages
            }
            "pak" | "rpf" | "vpk" | "bsa" | "ba2" | "forge" | "bundle" | "assets" | "ucas"
            | "utoc" | "arc" | "bin" | "big" | "dat" | "pck" | "bnk" | "wem" | "ytd" | "yft" => {
                Category::GameData
            }
            "exe" | "dll" | "sys" | "ocx" | "asi" | "node" => Category::Programs,
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "odt"
            | "rtf" | "csv" | "epub" => Category::Documents,
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "java" | "c" | "cpp" | "h" | "hpp"
            | "cs" | "go" | "lua" | "json" | "lock" | "map" | "o" | "obj" | "pdb" | "lib"
            | "rlib" | "rmeta" | "class" | "jar" | "wasm" => Category::Code,
            "log" | "tmp" | "temp" | "dmp" | "mdmp" | "etl" | "bak" | "old" | "cache" | "crdownload"
            | "part" => Category::LogsAndTemp,
            _ => Category::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Category::Video => "Videos",
            Category::Audio => "Music and audio",
            Category::Images => "Pictures",
            Category::Archives => "Zip files",
            Category::Installers => "Installers",
            Category::DiskImages => "Disk images",
            Category::GameData => "Game files",
            Category::Programs => "Programs",
            Category::Documents => "Documents",
            Category::Code => "Code and dev files",
            Category::LogsAndTemp => "Logs and temp files",
            Category::Other => "Other",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_extensions_map_to_categories() {
        assert_eq!(Category::from_extension(Some("mkv")), Category::Video);
        assert_eq!(Category::from_extension(Some("rpf")), Category::GameData);
        assert_eq!(Category::from_extension(Some("msi")), Category::Installers);
        assert_eq!(Category::from_extension(Some("dmp")), Category::LogsAndTemp);
        assert_eq!(Category::from_extension(Some("xyz")), Category::Other);
        assert_eq!(Category::from_extension(None), Category::Other);
    }

    #[test]
    fn every_category_has_a_label() {
        for category in Category::ALL {
            assert!(!category.label().is_empty());
        }
    }
}
