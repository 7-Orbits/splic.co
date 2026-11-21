import Image from "next/image";
import { AmbientGlow } from "@/components/ui/ambient-glow";
import { Button } from "@/components/ui/button";
import { downloadHref } from "@/lib/site-config";
import { platformMetadataLine } from "@/content/release";

/**
 * Centered hero (reference composition): two-line headline, centered lede
 * (max 640px), pill CTA row, platform meta line, then the full-width
 * product preview resting on the pastel glow. The preview is a solid white
 * window frame; the dark editor inside it belongs to the product identity.
 */
export function Hero() {
  return (
    <section
      id="hero"
      data-hero=""
      aria-labelledby="hero-heading"
      className="relative isolate overflow-clip pt-[calc(5.5rem+var(--nav-clearance))] pb-8 sm:pt-[calc(7.5rem+var(--nav-clearance))] md:pb-12 lg:pb-16"
    >
      {/* Daylight wash from above — the pastel blue sits behind the copy and
          fades before the preview so the frame reads as the lit object. */}
      <div
        data-glow-parallax=""
        className="pointer-events-none absolute inset-0 -z-10"
      >
        <div data-glow-hero="" data-glow-drift="" className="absolute inset-0">
          <AmbientGlow variant="top-center" />
        </div>
      </div>

      <div className="container-hero relative flex flex-col items-center text-center">
        <h1
          id="hero-heading"
          className="headline max-w-[16ch] text-hero text-text-primary"
        >
          <span className="block" data-hero-line="">
            You bring the vision.
          </span>
          <span className="block" data-hero-line="">
            Splic does the editing.
          </span>
        </h1>

        <p data-hero-fade="" className="lede mt-6 max-w-[640px]">
          Describe the video you want. Splic works inside editing workspace,
          checks the result, and refines it while you stay in control.
        </p>

        <div
          data-hero-fade=""
          className="mt-8 flex w-full flex-col items-stretch gap-3 sm:w-auto sm:flex-row sm:items-center sm:gap-4"
        >
          <Button href={downloadHref} size="lg" className="w-full sm:w-auto">
            Download Splic
          </Button>
          <Button
            href="/how-it-works"
            variant="secondary"
            size="lg"
            className="btn-hero-secondary w-full sm:w-auto"
          >
            See how it works
            <span aria-hidden="true">→</span>
          </Button>
        </div>

        <p
          data-hero-fade=""
          className="mt-5 text-sm text-text-tertiary"
        >
          {platformMetadataLine}
        </p>

        {/* Product preview — the single lit object under the headline. The
            frame supplies its own hairline + window shadow (no extra ring). */}
        <div
          data-hero-preview=""
          className="hero-preview mt-12 w-full sm:mt-14 lg:mt-16"
        >
          <figure className="w-full">
            <div
              className="glass-frame relative overflow-hidden rounded-2xl"
              style={{ boxShadow: "var(--shadow-hero-preview)" }}
            >
              <Image
                src="/filmcraft-hero.png"
                alt="Splic editing workspace preview"
                width={2400}
                height={1285}
                priority
                className="h-auto w-full object-cover"
                sizes="(min-width: 1280px) 1200px, 100vw"
              />
            </div>
          </figure>
        </div>
      </div>
    </section>
  );
}
