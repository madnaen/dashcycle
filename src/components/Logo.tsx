import React from 'react';

export const Logo: React.FC<{ className?: string }> = ({ className = 'h-7 w-7' }) => (
  <svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 32 32"
    fill="none"
    className={className}
    aria-hidden="true"
  >
    <rect width="32" height="32" rx="8" className="fill-emerald-500" />
    <rect
      x="9"
      y="10"
      width="14"
      height="10"
      rx="1.5"
      className="stroke-zinc-950"
      strokeWidth="2"
    />
    <path d="M14.5 13L18.5 15L14.5 17V13Z" className="fill-zinc-950" />
    <path
      d="M12 23H20"
      className="stroke-zinc-950"
      strokeWidth="2"
      strokeLinecap="round"
    />
  </svg>
);
