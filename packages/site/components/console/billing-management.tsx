"use client";

import { useState } from "react";
import { Button } from "@/components/ui/button";
import { ConfirmationDialog } from "./confirmation-dialog";

interface BillingManagementProps {
  planName: string;
}

export function BillingManagement({ planName }: BillingManagementProps) {
  const [confirmOpen, setConfirmOpen] = useState(false);

  return (
    <div className="flex flex-wrap items-center gap-2">
      <Button
        variant="secondary"
        size="sm"
        disabled
        title="Manage billing"
      >
        Manage in billing portal
      </Button>
      <Button
        variant="ghost"
        size="sm"
        onClick={() => setConfirmOpen(true)}
      >
        Cancel subscription
      </Button>

      <ConfirmationDialog
        open={confirmOpen}
        onClose={() => setConfirmOpen(false)}
        title={`Cancel ${planName} subscription?`}
        description="Your subscription will remain active until the end of the current billing period."
        confirmLabel="Cancel subscription"
        confirmDisabled={false}
        onConfirm={() => setConfirmOpen(false)}
      />
    </div>
  );
}
