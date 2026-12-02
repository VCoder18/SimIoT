import { beforeEach, describe, expect, it, vi } from "vitest";

// `vi.mock` is hoisted above the imports, so the spy has to be hoisted too.
const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

import type { Schematic, Solved } from "./schematic";
import { PINS, nextId, pinKey, pinVoltage } from "./schematic";
import { solveSchematic } from "./solver";

/** The same divider the Rust tests use, expressed as a drawing. */
const divider: Schematic = {
  components: [
    { id: "v", kind: "voltage_source", value: 10 },
    { id: "r1", kind: "resistor", value: 1000 },
    { id: "r2", kind: "resistor", value: 1000 },
    { id: "gnd", kind: "ground", value: 0 },
  ],
  wires: [
    { a: { component: "v", index: 0 }, b: { component: "r1", index: 0 } },
    { a: { component: "v", index: 1 }, b: { component: "gnd", index: 0 } },
    { a: { component: "r1", index: 1 }, b: { component: "r2", index: 0 } },
    { a: { component: "r2", index: 1 }, b: { component: "gnd", index: 0 } },
  ],
};

beforeEach(() => {
  invoke.mockReset();
});

describe("pinKey", () => {
  it("joins component and index with a colon, matching the Rust format", () => {
    expect(pinKey({ component: "r1", index: 0 })).toBe("r1:0");
    expect(pinKey({ component: "gnd", index: 0 })).toBe("gnd:0");
  });
});

describe("pinVoltage", () => {
  it("reads the net the pin landed on", () => {
    const solved: Solved = { voltages: [0, 10, 5], pin_to_net: { "r1:1": 2 } };

    expect(pinVoltage(solved, { component: "r1", index: 1 })).toBe(5);
  });

  it("returns NaN for a pin the builder never mapped", () => {
    const solved: Solved = { voltages: [0, 10], pin_to_net: {} };

    expect(pinVoltage(solved, { component: "r1", index: 1 })).toBeNaN();
  });
});

describe("PINS", () => {
  it("gives ground one pin and every two-terminal part two", () => {
    expect(PINS.ground).toBe(1);
    expect(PINS.resistor).toBe(2);
  });
});

describe("solveSchematic", () => {
  it("sends the schematic under its own key", async () => {
    invoke.mockResolvedValue({ voltages: [0, 10, 5], pin_to_net: {} });

    await solveSchematic(divider);

    expect(invoke).toHaveBeenCalledWith("solve_schematic", {
      schematic: divider,
    });
  });

  it("passes the build error through unchanged", async () => {
    invoke.mockRejectedValue("the schematic has no ground symbol");

    await expect(solveSchematic(divider)).rejects.toBe(
      "the schematic has no ground symbol",
    );
  });
});

describe("nextId", () => {
  it("starts at 1 on an empty canvas", () => {
    expect(nextId("resistor", [])).toBe("r1");
  });

  it("takes the lowest free number, not the count", () => {
    expect(nextId("resistor", [{ id: "r1" }, { id: "r3" }])).toBe("r2");
  });
});
