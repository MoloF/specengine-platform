import { within } from "@testing-library/react";
import { readNotifications, type Entry } from "../ui/notify";

// The notifications as a test reads them (docs/features/ui-notifications.md): the toasts drawn in the
// region outside the app's root, and the list of this tab's acts as the store holds it.

/** The toasts drawn, newest first. */
export function toastsShown(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>("[data-toast-region] .toast"));
}

/** The words of each toast drawn, newest first. */
export function toastWords(): string[] {
  return toastsShown().map((toast) => toast.querySelector(".toast-words")?.textContent ?? "");
}

/** The toast whose words are `words`, whole, or match it. */
export function toastOf(words: string | RegExp): HTMLElement {
  const found = toastsShown().find((toast) => {
    const text = toast.querySelector(".toast-words")?.textContent ?? "";
    return typeof words === "string" ? text === words : words.test(text);
  });
  if (found === undefined) {
    throw new Error(`no toast says ${String(words)}; drawn: ${JSON.stringify(toastWords())}`);
  }
  return found;
}

/** A toast's link back, its href. */
export function toastLink(toast: HTMLElement, name: string | RegExp = "Open"): string | null {
  return within(toast).getByRole("link", { name }).getAttribute("href");
}

/** The list of this tab's acts as the store holds it now. */
export function listed(): readonly Entry[] {
  return readNotifications().entries;
}
