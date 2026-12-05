/** Pricing configuration. */

export interface PlanEntitlement {
  label: string;
  value: string;
}

export interface EditingPlan {
  id: string;
  name: string;
  /** Monthly price in USD. */
  priceMonthly: number | null;
  audience: string;
  entitlements: PlanEntitlement[];
  cta: "download" | "choose";
}

export interface PremiumPlusPlan {
  id: string;
  name: string;
  description: string;
}

export interface StorageTier {
  id: string;
  planName: string;
  /** Monthly price in USD for the add-on. */
  priceMonthly: number | null;
  /** Storage amount quota string (e.g. 50 GB, 500 GB, 2 TB). */
  quota: string | null;
}

export const editingPlans: EditingPlan[] = [
  {
    id: "free",
    name: "Free",
    priceMonthly: 0,
    audience: "For trying Splic and editing by hand.",
    entitlements: [
      { label: "Editor", value: "Full manual editor" },
      { label: "Agent usage", value: "See plan details" },
      {
        label: "Included cloud storage",
        value: "5 GB included",
      },
      {
        label: "Paid plugin access",
        value: "Free plugins only",
      },
    ],
    cta: "download",
  },
  {
    id: "basic",
    name: "Basic",
    priceMonthly: 39,
    audience: "For regular creators who want agent help.",
    entitlements: [
      { label: "Editor", value: "Entire editor" },
      {
        label: "Agent usage",
        value: "3 million tokens",
      },
      {
        label: "Included cloud storage",
        value: "25 GB included",
      },
      {
        label: "Paid plugin access",
        value: "1 paid plugin per month",
      },
    ],
    cta: "choose",
  },
  {
    id: "standard",
    name: "Standard",
    priceMonthly: 79,
    audience: "For creators shipping video every week.",
    entitlements: [
      { label: "Editor", value: "Entire editor" },
      {
        label: "Agent usage",
        value: "10 million tokens",
      },
      {
        label: "Included cloud storage",
        value: "100 GB included",
      },
      {
        label: "Paid plugin access",
        value: "5 paid plugins per month",
      },
    ],
    cta: "choose",
  },
  {
    id: "premium",
    name: "Premium",
    priceMonthly: 139,
    audience: "For heavy use and larger projects.",
    entitlements: [
      { label: "Editor", value: "Entire editor" },
      {
        label: "Agent usage",
        value: "40 million tokens",
      },
      {
        label: "Included cloud storage",
        value: "500 GB included",
      },
      {
        label: "Paid plugin access",
        value: "10 paid plugins per month",
      },
    ],
    cta: "choose",
  },
];

export const premiumPlus: PremiumPlusPlan = {
  id: "premium-plus",
  name: "Premium+",
  description: "Need more? Premium+ is for teams and heavy use.",
};

export const storageTiers: StorageTier[] = [
  {
    id: "storage-basic",
    planName: "Basic",
    priceMonthly: 9,
    quota: "50 GB",
  },
  {
    id: "storage-standard",
    planName: "Standard",
    priceMonthly: 19,
    quota: "500 GB",
  },
  {
    id: "storage-premium",
    planName: "Premium",
    priceMonthly: 39,
    quota: "2 TB",
  },
];
