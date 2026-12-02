import { describe, expect, it } from "vitest";

import { BOX_HEIGHT, BOX_WIDTH, defaultPosition, pinPosition, type Placed } from "./geometry";

const resistor: Placed = {
  id: "r1",
  kind: "resistor",
  value: 1000,
  x: 10,
  y: 20,
};

const ground: Placed = { id: "g1", kind: "ground", value: 0, x: 10, y: 20 };

describe("pinPosition", () => {
  it("puts pin 0 on the left edge and pin 1 on the right, centred", () => {
    expect(pinPosition(resistor, 0)).toEqual({ x: 10, y: 20 + BOX_HEIGHT / 2 });
    expect(pinPosition(resistor, 1)).toEqual({
      x: 10 + BOX_WIDTH,
      y: 20 + BOX_HEIGHT / 2,
    });
  });

  it("puts a ground symbol's only pin at the top centre", () => {
    expect(pinPosition(ground, 0)).toEqual({ x: 10 + BOX_WIDTH / 2, y: 20 });
  });

  it("ignores the index for a one-pin part", () => {
    expect(pinPosition(ground, 7)).toEqual(pinPosition(ground, 0));
  });
});

describe("defaultPosition", () => {
  it("starts at the top-left margin", () => {
    expect(defaultPosition(0)).toEqual({ x: 60, y: 60 });
  });

  it("steps right by a box plus the gap", () => {
    expect(defaultPosition(1)).toEqual({ x: 220, y: 60 });
  });

  it("wraps to a new row after four", () => {
    expect(defaultPosition(4)).toEqual({ x: 60, y: 180 });
  });
});
