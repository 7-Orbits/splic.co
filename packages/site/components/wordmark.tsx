interface WordmarkProps {
  /** Append the .co handle, as used in the footer. */
  withHandle?: boolean;
  markSize?: number;
  className?: string;
}

export function Wordmark({
  withHandle = false,
  markSize = 18,
  className = "",
}: WordmarkProps) {
  const markWidth = Math.round(markSize * (134 / 150));

  return (
    <span
      className={`inline-flex items-center gap-2 select-none leading-none ${className}`}
    >
      {/* The PNG glyph ships light-gray (it was built for dark surfaces), so
          it is painted as an alpha mask filled with the ink text token —
          `var(--color-text-primary)` resolves to ink on the light pages and
          to near-white inside `[data-theme="dark"]` scopes (console). */}
      <span
        aria-hidden="true"
        className="shrink-0"
        style={{
          width: markWidth,
          height: markSize,
          backgroundColor: "var(--color-text-primary)",
          WebkitMaskImage: "url(/splic-mark.png)",
          maskImage: "url(/splic-mark.png)",
          WebkitMaskRepeat: "no-repeat",
          maskRepeat: "no-repeat",
          WebkitMaskPosition: "center",
          maskPosition: "center",
          WebkitMaskSize: "contain",
          maskSize: "contain",
        }}
      />
      <span className="text-[15px] font-medium tracking-tight text-text-primary">
        {withHandle ? (
          <>
            splic<span className="text-text-tertiary">.co</span>
          </>
        ) : (
          "Splic"
        )}
      </span>
    </span>
  );
}
