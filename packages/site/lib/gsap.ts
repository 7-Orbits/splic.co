import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";

let registered = false;

function register() {
  if (registered || typeof window === "undefined") return;
  gsap.registerPlugin(useGSAP, ScrollTrigger);
  registered = true;
}

register();

export const MOTION = {
  reveal: 0.9,
  revealDistance: 24,
  cardDistance: 32,
  cardStagger: 0.09,
  /* River's measured curve: cubic-bezier(.16, 1, .3, 1) ≈ expo.out. */
  ease: "expo.out",
  easeSoft: "power2.out",
} as const;

export { gsap, ScrollTrigger, useGSAP };
