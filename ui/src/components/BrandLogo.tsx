import type { CSSProperties } from "react";

export interface BrandLogoProps {
  size?: number;
  showWordmark?: boolean;
  variant?: "emblem" | "monochrome";
  className?: string;
}

export function BrandLogo({
  size = 24,
  showWordmark = false,
  variant = "emblem",
  className = "",
}: BrandLogoProps) {
  const isMono = variant === "monochrome";
  const glyphStyle: CSSProperties = {
    width: size,
    height: size,
    flexShrink: 0,
  };

  return (
    <span className={`inline-flex items-center gap-2 select-none ${className}`}>
      <svg
        viewBox="0 0 256 256"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        style={glyphStyle}
        aria-hidden="true"
      >
        {!isMono && (
          <>
            <rect
              x="12"
              y="12"
              width="232"
              height="232"
              rx="54"
              fill="var(--surface)"
            />
            <rect
              x="14"
              y="14"
              width="228"
              height="228"
              rx="52"
              stroke="var(--accent)"
              strokeOpacity="0.28"
              strokeWidth="4"
            />
          </>
        )}

        {/* Open-Source keyhole ring */}
        <path
          d="M 97 202 A 80 80 0 1 1 159 202 L 149 180 A 56 56 0 1 0 107 180 Z"
          fill={isMono ? "currentColor" : "var(--accent)"}
        />

        {/* Three curved sound waves */}
        <path
          d="M 94 111 Q 130 92 165 115"
          stroke={isMono ? "currentColor" : "var(--accent)"}
          strokeWidth="13"
          strokeLinecap="round"
        />
        <path
          d="M 101 136 Q 130 121 158 139"
          stroke={isMono ? "currentColor" : "var(--accent)"}
          strokeWidth="11.5"
          strokeLinecap="round"
        />
        <path
          d="M 108 160 Q 130 149 151 162"
          stroke={isMono ? "currentColor" : "var(--accent)"}
          strokeWidth="10"
          strokeLinecap="round"
        />
      </svg>

      {showWordmark && (
        <span className="font-brand text-[14px] font-semibold tracking-[-0.02em] text-fg">
          Sourcetify
        </span>
      )}
    </span>
  );
}
