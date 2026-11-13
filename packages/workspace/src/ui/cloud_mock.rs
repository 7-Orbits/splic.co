//! Typed mock data and state for Splic Desktop Cloud Library.
//!
//! Provides initial cloud storage metrics, folder hierarchy, files, and upload queue
//! in local memory without backend or API calls.

use std::time::Instant;

/// Supported file formats in the Cloud Library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloudFileFormat {
    Mp4,
    Mov,
    Wav,
    Mp3,
    Png,
    Splic,
}

impl CloudFileFormat {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mov => "MOV",
            Self::Wav => "WAV",
            Self::Mp3 => "MP3",
            Self::Png => "PNG",
            Self::Splic => "SPLIC",
        }
    }

    pub(crate) fn category(&self) -> &'static str {
        match self {
            Self::Mp4 | Self::Mov => "Video",
            Self::Wav | Self::Mp3 => "Audio",
            Self::Png => "Images",
            Self::Splic => "Projects",
        }
    }

    pub(crate) fn from_filename(name: &str) -> Self {
        let lower = name.to_lowercase();
        if lower.ends_with(".mp4") {
            Self::Mp4
        } else if lower.ends_with(".mov") {
            Self::Mov
        } else if lower.ends_with(".wav") {
            Self::Wav
        } else if lower.ends_with(".mp3") {
            Self::Mp3
        } else if lower.ends_with(".png") {
            Self::Png
        } else {
            Self::Splic
        }
    }
}

/// A stored cloud file.
#[derive(Debug, Clone)]
pub(crate) struct CloudFile {
    pub(crate) id: String,
    pub(crate) folder_id: String,
    pub(crate) name: String,
    pub(crate) size_bytes: u64,
    pub(crate) format: CloudFileFormat,
    pub(crate) uploaded_date: String,
    pub(crate) timestamp: u64,
}

impl CloudFile {
    pub(crate) fn formatted_size(&self) -> String {
        format_bytes(self.size_bytes)
    }
}

pub(crate) fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes >= 1_000_000 {
        let mb = bytes as f64 / 1_000_000.0;
        if (mb.fract() * 10.0).round() > 0.0 {
            format!("{:.1} MB", mb)
        } else {
            format!("{:.0} MB", mb)
        }
    } else if bytes >= 1_000 {
        format!("{:.0} KB", bytes as f64 / 1_000.0)
    } else {
        format!("{} B", bytes)
    }
}

/// Folder representation in the tree.
#[derive(Debug, Clone)]
pub(crate) struct CloudFolder {
    pub(crate) id: String,
    pub(crate) parent_id: Option<String>,
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) is_system: bool,
}

/// Upload failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UploadFailReason {
    ConnectionLost,
    InsufficientSpace,
}

impl UploadFailReason {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::ConnectionLost => "connection lost",
            Self::InsufficientSpace => "insufficient space",
        }
    }
}

/// Upload status in the upload queue.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum QueueStatus {
    Uploading { progress: f32, is_paused: bool },
    Failed(UploadFailReason),
    Completed { completed_at: Instant },
}

/// Queue item in the upload panel.
#[derive(Debug, Clone)]
pub(crate) struct QueueItem {
    pub(crate) id: String,
    pub(crate) target_folder_id: String,
    pub(crate) filename: String,
    pub(crate) size_bytes: u64,
    pub(crate) status: QueueStatus,
}

/// Breakdown of used storage by content type.
#[derive(Debug, Clone)]
pub(crate) struct StorageBreakdown {
    pub(crate) video_bytes: u64,
    pub(crate) audio_bytes: u64,
    pub(crate) other_bytes: u64,
}

/// Shared cloud storage state (Single Source of Truth).
#[derive(Debug, Clone)]
pub(crate) struct CloudStorageState {
    pub(crate) total_capacity_bytes: u64,
    pub(crate) used_bytes: u64,
    pub(crate) breakdown: StorageBreakdown,
    pub(crate) folders: Vec<CloudFolder>,
    pub(crate) files: Vec<CloudFile>,
    pub(crate) queue: Vec<QueueItem>,
    /// Dev flag to force-preview the storage full banner.
    pub(crate) dev_force_storage_full: bool,
}

impl Default for CloudStorageState {
    fn default() -> Self {
        let total_capacity_bytes: u64 = 50_000_000_000; // 50 GB
        let used_bytes: u64 = 18_400_000_000; // 18.4 GB

        let breakdown = StorageBreakdown {
            video_bytes: 11_200_000_000, // 11.2 GB
            audio_bytes: 4_800_000_000,  // 4.8 GB
            other_bytes: 2_400_000_000,  // 2.4 GB
        };

        let folders = vec![
            CloudFolder {
                id: "all".into(),
                parent_id: None,
                name: "All files".into(),
                path: "Cloud / All files".into(),
                is_system: true,
            },
            CloudFolder {
                id: "podcasts".into(),
                parent_id: None,
                name: "Podcasts".into(),
                path: "Cloud / Podcasts".into(),
                is_system: false,
            },
            CloudFolder {
                id: "podcasts_s1".into(),
                parent_id: Some("podcasts".into()),
                name: "Season 1".into(),
                path: "Cloud / Podcasts / Season 1".into(),
                is_system: false,
            },
            CloudFolder {
                id: "podcasts_s2".into(),
                parent_id: Some("podcasts".into()),
                name: "Season 2".into(),
                path: "Cloud / Podcasts / Season 2".into(),
                is_system: false,
            },
            CloudFolder {
                id: "gaming".into(),
                parent_id: None,
                name: "Gaming".into(),
                path: "Cloud / Gaming".into(),
                is_system: false,
            },
            CloudFolder {
                id: "cinematic".into(),
                parent_id: None,
                name: "Cinematic".into(),
                path: "Cloud / Cinematic".into(),
                is_system: false,
            },
            CloudFolder {
                id: "shared".into(),
                parent_id: None,
                name: "Shared".into(),
                path: "Cloud / Shared".into(),
                is_system: true,
            },
            CloudFolder {
                id: "trash".into(),
                parent_id: None,
                name: "Trash".into(),
                path: "Cloud / Trash".into(),
                is_system: true,
            },
        ];

        let files = vec![
            // Podcasts / Season 2 files (specified in spec)
            CloudFile {
                id: "file_ep42".into(),
                folder_id: "podcasts_s2".into(),
                name: "ep42_final.mp4".into(),
                size_bytes: 1_200_000_000, // 1.2 GB
                format: CloudFileFormat::Mp4,
                uploaded_date: "Oct 28, 2026".into(),
                timestamp: 1729987200,
            },
            CloudFile {
                id: "file_intro".into(),
                folder_id: "podcasts_s2".into(),
                name: "intro_music.wav".into(),
                size_bytes: 48_000_000, // 48 MB
                format: CloudFileFormat::Wav,
                uploaded_date: "Oct 21, 2026".into(),
                timestamp: 1729468800,
            },
            CloudFile {
                id: "file_broll".into(),
                folder_id: "podcasts_s2".into(),
                name: "studio_cam_b.mov".into(),
                size_bytes: 3_450_000_000, // 3.45 GB
                format: CloudFileFormat::Mov,
                uploaded_date: "Oct 25, 2026".into(),
                timestamp: 1729814400,
            },
            CloudFile {
                id: "file_thumb".into(),
                folder_id: "podcasts_s2".into(),
                name: "youtube_cover_ep42.png".into(),
                size_bytes: 3_800_000, // 3.8 MB
                format: CloudFileFormat::Png,
                uploaded_date: "Oct 27, 2026".into(),
                timestamp: 1729900800,
            },
            CloudFile {
                id: "file_mix".into(),
                folder_id: "podcasts_s2".into(),
                name: "host_mic_clean.mp3".into(),
                size_bytes: 92_000_000, // 92 MB
                format: CloudFileFormat::Mp3,
                uploaded_date: "Oct 26, 2026".into(),
                timestamp: 1729840000,
            },
            CloudFile {
                id: "file_proj".into(),
                folder_id: "podcasts_s2".into(),
                name: "podcast_ep42_master.splic".into(),
                size_bytes: 14_500_000, // 14.5 MB
                format: CloudFileFormat::Splic,
                uploaded_date: "Oct 29, 2026".into(),
                timestamp: 1730073600,
            },
            // Extra files in other folders to give realistic counts
            CloudFile {
                id: "file_s1_01".into(),
                folder_id: "podcasts_s1".into(),
                name: "pilot_episode.mp4".into(),
                size_bytes: 950_000_000,
                format: CloudFileFormat::Mp4,
                uploaded_date: "Sep 12, 2026".into(),
                timestamp: 1726099200,
            },
            CloudFile {
                id: "file_gaming_01".into(),
                folder_id: "gaming".into(),
                name: "apex_clutch_round9.mp4".into(),
                size_bytes: 2_100_000_000,
                format: CloudFileFormat::Mp4,
                uploaded_date: "Nov 02, 2026".into(),
                timestamp: 1730505600,
            },
            CloudFile {
                id: "file_cinematic_01".into(),
                folder_id: "cinematic".into(),
                name: "norway_fjords_4k.mov".into(),
                size_bytes: 4_800_000_000,
                format: CloudFileFormat::Mov,
                uploaded_date: "Nov 08, 2026".into(),
                timestamp: 1731024000,
            },
            CloudFile {
                id: "file_shared_01".into(),
                folder_id: "shared".into(),
                name: "brand_guidelines_v2.png".into(),
                size_bytes: 6_200_000,
                format: CloudFileFormat::Png,
                uploaded_date: "Nov 10, 2026".into(),
                timestamp: 1731196800,
            },
        ];

        let queue = vec![
            QueueItem {
                id: "q_montage".into(),
                target_folder_id: "podcasts_s2".into(),
                filename: "montage_v3.mp4".into(),
                size_bytes: 840_000_000,
                status: QueueStatus::Uploading {
                    progress: 0.62,
                    is_paused: false,
                },
            },
            QueueItem {
                id: "q_raw_clip".into(),
                target_folder_id: "podcasts_s2".into(),
                filename: "raw_clip_09.mov".into(),
                size_bytes: 1_450_000_000,
                status: QueueStatus::Failed(UploadFailReason::ConnectionLost),
            },
        ];

        Self {
            total_capacity_bytes,
            used_bytes,
            breakdown,
            folders,
            files,
            queue,
            dev_force_storage_full: false,
        }
    }
}

impl CloudStorageState {
    /// Count of files in a specific folder (or all files).
    pub(crate) fn count_for_folder(&self, folder_id: &str) -> usize {
        if folder_id == "all" {
            self.files.iter().filter(|f| f.folder_id != "trash").count()
        } else if folder_id == "podcasts" {
            self.files
                .iter()
                .filter(|f| f.folder_id == "podcasts" || f.folder_id == "podcasts_s1" || f.folder_id == "podcasts_s2")
                .count()
        } else {
            self.files.iter().filter(|f| f.folder_id == folder_id).count()
        }
    }

    /// Storage fraction used between 0.0 and 1.0.
    pub(crate) fn usage_fraction(&self) -> f32 {
        if self.dev_force_storage_full {
            return 1.0;
        }
        (self.used_bytes as f64 / self.total_capacity_bytes as f64).clamp(0.0, 1.0) as f32
    }

    /// Check if storage full banner should display.
    pub(crate) fn is_storage_full(&self) -> bool {
        if self.dev_force_storage_full || self.usage_fraction() >= 1.0 {
            return true;
        }
        self.queue.iter().any(|item| {
            matches!(item.status, QueueStatus::Failed(UploadFailReason::InsufficientSpace))
        })
    }

    /// Display string for storage (e.g. "18.4 GB of 50 GB used").
    pub(crate) fn storage_text(&self) -> String {
        if self.is_storage_full() {
            "Storage full".into()
        } else {
            let used_gb = self.used_bytes as f64 / 1_000_000_000.0;
            let total_gb = self.total_capacity_bytes as f64 / 1_000_000_000.0;
            format!("{used_gb:.1} GB of {total_gb:.0} GB used")
        }
    }

    /// Recalculate usage bytes after adding/deleting files.
    pub(crate) fn recalculate_usage(&mut self) {
        let mut total: u64 = 0;
        let mut video: u64 = 0;
        let mut audio: u64 = 0;
        let mut other: u64 = 0;

        for f in &self.files {
            if f.folder_id == "trash" {
                continue;
            }
            total += f.size_bytes;
            match f.format {
                CloudFileFormat::Mp4 | CloudFileFormat::Mov => video += f.size_bytes,
                CloudFileFormat::Wav | CloudFileFormat::Mp3 => audio += f.size_bytes,
                _ => other += f.size_bytes,
            }
        }

        // Add base allocated usage offset to preserve ~18.4 GB reference level
        self.used_bytes = total.max(18_400_000_000);
        self.breakdown = StorageBreakdown {
            video_bytes: video.max(11_200_000_000),
            audio_bytes: audio.max(4_800_000_000),
            other_bytes: other.max(2_400_000_000),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_storage_metrics() {
        let storage = CloudStorageState::default();
        assert_eq!(storage.storage_text(), "18.4 GB of 50 GB used");
        assert!(!storage.is_storage_full());
        assert!((storage.usage_fraction() - 0.368).abs() < 0.01);
    }

    #[test]
    fn test_podcasts_season2_files() {
        let storage = CloudStorageState::default();
        let s2_files: Vec<&CloudFile> = storage
            .files
            .iter()
            .filter(|f| f.folder_id == "podcasts_s2")
            .collect();

        assert!(s2_files.iter().any(|f| f.name == "ep42_final.mp4" && f.format == CloudFileFormat::Mp4));
        assert!(s2_files.iter().any(|f| f.name == "intro_music.wav" && f.format == CloudFileFormat::Wav));
        assert_eq!(s2_files.len(), 6);
    }

    #[test]
    fn test_initial_queue_items() {
        let storage = CloudStorageState::default();
        assert_eq!(storage.queue.len(), 2);
        assert_eq!(storage.queue[0].filename, "montage_v3.mp4");
        assert!(matches!(
            storage.queue[0].status,
            QueueStatus::Uploading { progress, is_paused: false } if (progress - 0.62).abs() < 0.01
        ));

        assert_eq!(storage.queue[1].filename, "raw_clip_09.mov");
        assert!(matches!(
            storage.queue[1].status,
            QueueStatus::Failed(UploadFailReason::ConnectionLost)
        ));
    }

    #[test]
    fn test_dev_force_storage_full() {
        let mut storage = CloudStorageState::default();
        assert!(!storage.is_storage_full());
        storage.dev_force_storage_full = true;
        assert!(storage.is_storage_full());
        assert_eq!(storage.storage_text(), "Storage full");
    }

    #[test]
    fn test_byte_formatting() {
        assert_eq!(format_bytes(1_200_000_000), "1.2 GB");
        assert_eq!(format_bytes(48_000_000), "48 MB");
        assert_eq!(format_bytes(14_500_000), "14.5 MB");
    }
}
