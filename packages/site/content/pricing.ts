/** Pricing configuration. */

export interface PlanEntitlement {
  label: string;
  value: string;
  confirmed: boolean;
}

export interface EditingPlan {
  id: string;
  name: string;
  /** Monthly price in USD. Null while unconfirmed. */
  priceMonthly: number | null;
  confirmed: boolean;
  audience: string;
  entitlements: PlanEntitlement[];
  cta: "download" | "choose";
}

export interface PremiumPlusPlan {
  id: string;
  name: string;
  description: string;
  confirmed: boolean;
}

export interface StorageTier {
  id: string;
  planName: string;
  /** Monthly price in USD for the add-on. Null while unconfirmed. */
  priceMonthly: number | null;
  /** Storage amount quota string (e.g. 50 GB, 500 GB, 2 TB). */
  quota: string | null;
  confirmed: boolean;
}

export const editingPlans: EditingPlan[] = [
  {
    id: "free",
    name: "Free",
    priceMonthly: 0,
    confirmed: true,
    audience: "For trying Splic and editing by hand.",
    entitlements: [
      { label: "Editor", value: "Full manual editor", confirmed: true },
      { label: "Agent usage", value: "See plan details", confirmed: true },
      {
        label: "Included cloud storage",
        value: "5 GB included",
        confirmed: true,
      },
      {
        label: "Paid plugin access",
        value: "Free plugins only",
        confirmed: true,
      },
    ],
    cta: "download",
  },
  {
    id: "basic",
    name: "Basic",
    priceMonthly: 39,
    confirmed: true,
    audience: "For regular creators who want agent help.",
    entitlements: [
      { label: "Editor", value: "Entire editor", confirmed: true },
      {
        label: "Agent usage",
        value: "3 million tokens",
        confirmed: true,
      },
      {
        label: "Included cloud storage",
        value: "25 GB included",
        confirmed: true,
      },
      {
        label: "Paid plugin access",
        value: "1 paid plugin per month",
        confirmed: true,
      },
    ],
    cta: "choose",
  },
  {
    id: "standard",
    name: "Standard",
    priceMonthly: 79,
    confirmed: true,
    audience: "For creators shipping video every week.",
    entitlements: [
      { label: "Editor", value: "Entire editor", confirmed: true },
      {
        label: "Agent usage",
        value: "10 million tokens",
        confirmed: true,
      },
      {
        label: "Included cloud storage",
        value: "100 GB included",
        confirmed: true,
      },
      {
        label: "Paid plugin access",
        value: "5 paid plugins per month",
        confirmed: true,
      },
    ],
    cta: "choose",
  },
  {
    id: "premium",
    name: "Premium",
    priceMonthly: 139,
    confirmed: true,
    audience: "For heavy use and larger projects.",
    entitlements: [
      { label: "Editor", value: "Entire editor", confirmed: true },
      {
        label: "Agent usage",
        value: "40 million tokens",
        confirmed: true,
      },
      {
        label: "Included cloud storage",
        value: "500 GB included",
        confirmed: true,
      },
      {
        label: "Paid plugin access",
        value: "10 paid plugins per month",
        confirmed: true,
      },
    ],
    cta: "choose",
  },
];

export const premiumPlus: PremiumPlusPlan = {
  id: "premium-plus",
  name: "Premium+",
  description: "Need more? Premium+ is for teams and heavy use.",
  confirmed: false,
};

export const storageTiers: StorageTier[] = [
  {
    id: "storage-basic",
    planName: "Basic",
    priceMonthly: 9,
    quota: "50 GB",
    confirmed: true,
  },
  {
    id: "storage-standard",
    planName: "Standard",
    priceMonthly: 19,
    quota: "500 GB",
    confirmed: true,
  },
  {
    id: "storage-premium",
    planName: "Premium",
    priceMonthly: 39,
    quota: "2 TB",
    confirmed: true,
  },
];

export const lowestConfirmedPaidPrice: number | null = (() => {
  const confirmed = editingPlans
    .filter((plan) => plan.confirmed && plan.priceMonthly !== null && plan.priceMonthly > 0)
    .map((plan) => plan.priceMonthly as number);
  return confirmed.length > 0 ? Math.min(...confirmed) : null;
})();

export const anyPricingConfirmed = editingPlans.some((plan) => plan.confirmed);
