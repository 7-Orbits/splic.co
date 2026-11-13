/**
 * Typed mock data for Splic Desktop Workspaces and Templates.
 * Provides the workspaces (id, name, description, featureLine, shortcutKey, thumbnail, templates[])
 * and the templates (id, name, workspaceId).
 */

import filmcraftThumbnail from "../../assets/vendor_thumbnails/filmcraft_thumbnail.jpeg";
import effectcraftThumbnail from "../../assets/vendor_thumbnails/effectcraft_thumbnail.jpeg";

export interface WorkspaceTemplate {
  id: string;
  name: string;
  workspaceId: string;
}

export interface WorkspaceItem {
  id: string;
  name: string;
  description: string;
  featureLine: string;
  shortcutKey: string;
  thumbnail: string;
  templates: WorkspaceTemplate[];
}

export const WORKSPACES: WorkspaceItem[] = [
  {
    id: "filmcraft",
    name: "FilmCraft",
    description: "Create and edit videos.",
    featureLine: "Timeline · Multi-track · Cuts, audio, export",
    shortcutKey: "1",
    thumbnail: filmcraftThumbnail,
    templates: [
      { id: "podcast-episode", name: "Podcast Episode", workspaceId: "filmcraft" },
      { id: "interview-cut", name: "Interview Cut", workspaceId: "filmcraft" },
      { id: "vlog-starter", name: "Vlog Starter", workspaceId: "filmcraft" },
    ],
  },
  {
    id: "effectcraft",
    name: "EffectCraft",
    description: "Create motion graphics and visual effects.",
    featureLine: "Node graph · Keyframes · Compositing",
    shortcutKey: "2",
    thumbnail: effectcraftThumbnail,
    templates: [
      { id: "lower-thirds-pack", name: "Lower Thirds Pack", workspaceId: "effectcraft" },
      { id: "title-sequence", name: "Title Sequence", workspaceId: "effectcraft" },
      { id: "glitch-transitions", name: "Glitch Transitions", workspaceId: "effectcraft" },
    ],
  },
];
