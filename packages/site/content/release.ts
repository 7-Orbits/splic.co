/** Release configuration drives download-related claims on the site. */

export type ReleaseStage = "early-access" | "live";

export type PlatformStatus = "available" | "unsupported";

export type PlatformId = "macos" | "windows" | "linux";

export interface PlatformRelease {
  id: PlatformId;
  name: string;
  status: PlatformStatus;
  /** Semantic version of the latest release, or null when none exists. */
  version: string | null;
  /** ISO date of the latest release, or null when none exists. */
  releaseDate: string | null;
  arch: string[];
  formats: string[];
  /** Direct download URL. Required when status is "available". */
  url: string | null;
  minOS: string | null;
  requirements: string[];
  checksum: { algorithm: string; value: string } | null;
  signatureNote: string | null;
}

export const releaseStage: ReleaseStage = "live";

export const siteDomain = "https://splic.co";

export const platforms: PlatformRelease[] = [
  {
    id: "macos",
    name: "macOS",
    status: "available",
    version: null,
    releaseDate: null,
    arch: [],
    formats: [],
    url: null,
    minOS: null,
    requirements: [],
    checksum: null,
    signatureNote: null,
  },
  {
    id: "windows",
    name: "Windows",
    status: "available",
    version: null,
    releaseDate: null,
    arch: [],
    formats: [],
    url: null,
    minOS: null,
    requirements: [],
    checksum: null,
    signatureNote: null,
  },
  {
    id: "linux",
    name: "Linux",
    status: "available",
    version: null,
    releaseDate: null,
    arch: [],
    formats: [],
    url: null,
    minOS: null,
    requirements: [],
    checksum: null,
    signatureNote: null,
  },
];

/** Platforms with a verified public release. Empty while pre-launch. */
export const availablePlatforms = platforms.filter(
  (platform) => platform.status === "available",
);

export const isEarlyAccess: boolean = (releaseStage as ReleaseStage) === "early-access";

/** Hero/footer metadata line describing platform availability. */
export const platformMetadataLine =
  "Desktop app · " + availablePlatforms.map((platform) => platform.name).join(" · ");
