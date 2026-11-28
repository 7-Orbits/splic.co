import { Button } from "@/components/ui/button";
import type { EditingPlan } from "@/content/pricing";

interface PlanCardProps {
  plan: EditingPlan;
}

export function PlanCard({ plan }: PlanCardProps) {
  return (
    <div data-spotlight="" className="glass flex flex-col rounded-3xl p-6">
      <h3 className="text-2xl font-semibold tracking-[-0.01em] text-text-primary">
        {plan.name}
      </h3>
      <p className="mt-2 text-md text-text-tertiary">{plan.audience}</p>
      <p className="mt-5 flex items-baseline gap-1 text-text-primary">
        <span className="text-md text-text-secondary">$</span>
        <span className="text-section font-semibold tabular-nums">
          {plan.priceMonthly ?? 0}
        </span>
        <span className="text-md text-text-secondary">/month</span>
      </p>
      <ul className="mt-6 flex flex-1 flex-col gap-3 border-t border-border-subtle pt-6">
        {plan.entitlements.map((entitlement) => (
          <li key={entitlement.label} className="text-md">
            <span className="block text-text-tertiary">{entitlement.label}</span>
            <span className="mt-0.5 block text-text-primary">
              {entitlement.value}
            </span>
          </li>
        ))}
      </ul>
      <div className="mt-6">
        {plan.cta === "download" ? (
          <Button
            href="/download"
            variant="secondary"
            className="w-full"
          >
            Download Splic
          </Button>
        ) : (
          <Button href="/download" className="w-full">Choose {plan.name}</Button>
        )}
      </div>
    </div>
  );
}
