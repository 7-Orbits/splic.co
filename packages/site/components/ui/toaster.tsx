"use client";

import { Toaster as SonnerToaster } from "sonner";
import { AlertCircle, AlertTriangle, CheckCircle2, Info } from "lucide-react";

/**
 * Global Toaster aligned with Splic's light visual system:
 * - Surfaces: elevated gray paper (`--color-surface-elevated`) on white
 * - Borders: hairline ink (`--color-border-default`)
 * - Typography: Inter font stack with crisp hierarchy
 * - Accents: Splic system status tokens for error, info, warning, success
 * All colors resolve through design tokens so the toast follows any
 * scoped theme (light marketing pages today, dark scopes if reused).
 */
export function Toaster() {
  return (
    <SonnerToaster
      theme="light"
      position="bottom-right"
      richColors={false}
      closeButton
      gap={8}
      toastOptions={{
        style: {
          background: "var(--color-surface-elevated)",
          borderColor: "var(--color-border-default)",
          color: "var(--color-text-primary)",
          borderRadius: "12px",
          boxShadow: "var(--shadow-surface)",
          fontFamily: "var(--font-sans), sans-serif",
        },
        classNames: {
          toast:
            "group font-sans !bg-[var(--color-surface-elevated)] !text-[var(--color-text-primary)] !border-[var(--color-border-default)] !rounded-[12px] shadow-[var(--shadow-surface)] text-[13px] p-4",
          title:
            "!text-[var(--color-text-primary)] !font-medium text-[13px] tracking-tight",
          description:
            "!text-[var(--color-text-secondary)] text-[12.5px] leading-relaxed mt-0.5",
          actionButton:
            "!bg-[var(--color-surface-inverse)] !text-[var(--color-text-inverse)] text-xs font-medium rounded-md",
          cancelButton:
            "!bg-[var(--color-surface-interactive)] !text-[var(--color-text-secondary)] text-xs font-medium rounded-md",
          closeButton:
            "!bg-[var(--color-surface-raised)] !border-[var(--color-border-default)] !text-[var(--color-text-secondary)] hover:!text-[var(--color-text-primary)]",
          error: "!border-[var(--color-accent-error)]/40",
          warning: "!border-[var(--color-accent-warning)]/40",
          info: "!border-[var(--color-accent-secondary)]/40",
          success: "!border-[var(--color-accent-success)]/40",
        },
      }}
      icons={{
        error: (
          <AlertCircle
            className="h-4 w-4 text-[var(--color-accent-error)] shrink-0"
            aria-hidden="true"
          />
        ),
        warning: (
          <AlertTriangle
            className="h-4 w-4 text-[var(--color-accent-warning)] shrink-0"
            aria-hidden="true"
          />
        ),
        info: (
          <Info
            className="h-4 w-4 text-[var(--color-accent-secondary)] shrink-0"
            aria-hidden="true"
          />
        ),
        success: (
          <CheckCircle2
            className="h-4 w-4 text-[var(--color-accent-success)] shrink-0"
            aria-hidden="true"
          />
        ),
      }}
    />
  );
}
