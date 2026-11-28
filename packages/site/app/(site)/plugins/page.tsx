import type { Metadata } from "next";
import { PluginCard } from "@/components/plugins/plugin-card";
import { AmbientGlow } from "@/components/ui/ambient-glow";
import { SectionHeading } from "@/components/ui/section-heading";
import { plugins } from "@/content/plugins";

export const metadata: Metadata = {
  title: "Plugins",
  description:
    "Specialized editing workflows for gaming, podcasts, cinematic video and more, built to work inside Splic.",
};

export default function PluginsPage() {
  return (
    <main id="main" className="flex-1">
      <section
        aria-labelledby="plugins-page-heading"
        className="pt-20 pb-8 md:pb-12 lg:pt-28 lg:pb-16"
      >
        <div className="container-page flex flex-col items-center">
          <SectionHeading
            id="plugins-page-heading"
            asPageHeading
            align="center"
            title="Plugins for every kind of video."
            description="Specialized editing workflows that work inside Splic."
          />
        </div>
      </section>

      <section
        aria-labelledby="plugins-catalogue-heading"
        className="relative isolate overflow-clip section-pad bg-surface-raised"
      >
        <AmbientGlow variant="side-right" opacity={0.55} />
        <div className="container-page">
          <h2 id="plugins-catalogue-heading" className="sr-only">
            Plugin catalogue
          </h2>

          <div data-reveal-group="" className="grid gap-4 md:grid-cols-2">
            {plugins.map((plugin) => (
              <PluginCard key={plugin.slug} plugin={plugin} />
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}
