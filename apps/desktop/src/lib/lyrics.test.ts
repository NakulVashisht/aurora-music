import { describe, expect, it } from "vitest";
import { activeIndex, type LyricsDoc } from "./lyrics";

const doc: LyricsDoc = {
  lines: [
    { start_ms: 1000, text: "one", words: [] },
    { start_ms: 2500, text: "two", words: [] },
    { start_ms: 5000, text: "three", words: [] },
  ],
};

describe("activeIndex", () => {
  it("is null before the first line and for empty docs", () => {
    expect(activeIndex(doc, 999)).toBeNull();
    expect(activeIndex({ lines: [] }, 0)).toBeNull();
  });

  it("holds the previous line between starts", () => {
    expect(activeIndex(doc, 1000)).toBe(0);
    expect(activeIndex(doc, 2499)).toBe(0);
    expect(activeIndex(doc, 2500)).toBe(1);
    expect(activeIndex(doc, 99_000)).toBe(2);
  });
});