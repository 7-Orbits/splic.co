import { FaqAccordion } from "@/components/ui/faq-accordion";
import { faqs } from "@/content/faq";

export function FaqSection() {
  return (
    <section
      id="faq"
      aria-labelledby="faq-heading"
      className="section-pad"
    >
      <div className="container-page">
        <div data-reveal="" className="max-w-[640px]">
          <h2
            id="faq-heading"
            className="headline text-section text-text-primary"
          >
            Questions, answered plainly.
          </h2>
        </div>
        <div className="mt-10 max-w-[800px]">
          <FaqAccordion items={faqs} idPrefix="home-faq" />
        </div>
      </div>
    </section>
  );
}
