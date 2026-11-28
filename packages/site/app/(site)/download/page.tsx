import type { Metadata } from "next";
import Link from "next/link";
import { PlatformSelector } from "@/components/download/platform-selector";
import { AmbientGlow } from "@/components/ui/ambient-glow";
import { SectionHeading } from "@/components/ui/section-heading";
import { platforms } from "@/content/release";

export const metadata: Metadata = {
  title: "Download Splic for macOS, Windows and Linux",
  description: "Choose your operating system and download the Splic installer.",
};

export default function DownloadPage() {
  return (
    <main id="main" className="flex-1">
      <section
        aria-labelledby="download-heading"
        className="pt-20 pb-8 md:pb-12 lg:pt-28 lg:pb-16"
      >
        <div className="container-page flex flex-col items-center">
          <SectionHeading
            id="download-heading"
            asPageHeading
            align="center"
            title="Download Splic."
            description="Choose your operating system. The installer includes everything you need for local editing."
          />
        </div>
      </section>

      <section
        aria-labelledby="download-panel-heading"
        className="relative isolate overflow-clip section-pad bg-surface-raised"
      >
        <AmbientGlow variant="side-right" opacity={0.6} />
        <div className="container-page">
          <h2 id="download-panel-heading" className="sr-only">
            Installers
          </h2>

          <PlatformSelector platforms={platforms} />
        </div>
      </section>

      <section
        aria-labelledby="download-next-heading"
        className="section-pad"
      >
        <div className="container-page">
          <div data-reveal="" className="max-w-[640px]">
            <h2
              id="download-next-heading"
              className="headline text-section text-text-primary"
            >
              What happens after you install
            </h2>
            <p className="lede mt-5">
              Once Splic is installed, you&apos;ll create or open a project,
              describe an edit in plain language, review the agent&apos;s
              changes and export your video.
            </p>
            <p className="mt-6">
              <Link
                href="/how-it-works"
                className="text-md font-medium text-accent-primary transition-all hover:underline hover:underline-offset-4"
              >
                See how Splic works →
              </Link>
            </p>
          </div>
        </div>
      </section>
    </main>
  );
}
