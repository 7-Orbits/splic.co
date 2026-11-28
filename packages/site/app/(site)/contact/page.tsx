import type { Metadata } from "next";
import { AmbientGlow } from "@/components/ui/ambient-glow";
import { Button } from "@/components/ui/button";
import { siteConfig, contactHref } from "@/lib/site-config";

export const metadata: Metadata = {
  title: "Contact",
  description:
    "How to reach the Splic team for product updates, sales and support.",
};

export default function ContactPage() {
  return (
    <main id="main" className="flex-1">
      <section className="relative isolate overflow-clip pt-20 pb-16 md:pb-20 lg:pt-28 lg:pb-28">
        <AmbientGlow variant="top-center" opacity={0.5} />
        <div className="container-page flex flex-col items-center">
          <div data-reveal="" className="flex max-w-[640px] flex-col items-center text-center">
            <p className="eyebrow">Contact</p>
            <h1
              className="headline mt-4 text-page text-text-primary"
            >
              Get in touch.
            </h1>
            <p className="lede mt-5">
              Have questions or feedback? Connect with the Splic team on GitHub
              or get in touch for enterprise enquiries.
            </p>
          </div>

          <div
            data-reveal-group=""
            className="mt-12 flex w-full max-w-[720px] flex-col gap-4"
          >
            <div className="glass rounded-3xl p-6 sm:p-7">
              <h2 className="text-xl font-semibold tracking-[-0.01em] text-text-primary">
                Community and support
              </h2>
              <p className="mt-2 text-md text-text-secondary">
                For project updates, feature requests, issues or pull requests,
                connect with us on GitHub.
              </p>
              <div className="mt-5 flex flex-wrap gap-3">
                <Button href={siteConfig.links.repository} variant="secondary">
                  Open GitHub repo
                  <span aria-hidden="true">↗</span>
                </Button>
                {contactHref ? (
                  <Button href={contactHref}>Email us</Button>
                ) : null}
              </div>
            </div>

            <div className="glass rounded-3xl p-6 sm:p-7">
              <h2 className="text-xl font-semibold tracking-[-0.01em] text-text-primary">
                Sales enquiries
              </h2>
              <p className="mt-2 text-md text-text-secondary">
                Plans, entitlements and storage options are published on the
                pricing page. For volume licensing or custom workflows, reach out
                to our team.
              </p>
              <div className="mt-5">
                <Button href="/pricing" variant="secondary">
                  See pricing
                </Button>
              </div>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
