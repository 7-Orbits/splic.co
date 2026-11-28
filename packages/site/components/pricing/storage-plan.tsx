import { Button } from "@/components/ui/button";
import { StatusBadge } from "@/components/ui/status-badge";
import type { StorageTier } from "@/content/pricing";

export function StoragePlan({ tier }: { tier: StorageTier }) {
  return (
    <div data-spotlight="" className="glass flex flex-col rounded-3xl p-6">
      <div className="flex items-center justify-between gap-3">
        <h3 className="text-md font-semibold text-text-primary">
          {tier.planName}
        </h3>
        <StatusBadge>Add-on</StatusBadge>
      </div>
      <p className="mt-4 text-text-primary">
        <span className="flex items-baseline gap-1">
          <span className="text-md text-text-secondary">$</span>
          <span className="text-2xl font-semibold tabular-nums">
            {tier.priceMonthly}
          </span>
          <span className="text-md text-text-secondary">/month</span>
        </span>
      </p>
      <p className="mt-3 text-md text-text-tertiary">
        Storage amount: {tier.quota}
      </p>
      <div className="mt-6">
        <Button href="/download" variant="secondary" className="w-full">
          Choose {tier.planName}
        </Button>
      </div>
    </div>
  );
}
