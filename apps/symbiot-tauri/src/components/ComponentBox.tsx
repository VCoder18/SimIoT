import type { PointerEvent } from "react";

import {
  BOX_HEIGHT,
  BOX_WIDTH,
  PIN_RADIUS,
  pinPosition,
  type Placed,
} from "@/lib/geometry";
import { PINS, pinKey, pinVoltage, type Pin, type Solved } from "@/lib/schematic";
import { cn } from "@/lib/utils";

const LABEL: Record<Placed["kind"], string> = {
  resistor: "R",
  capacitor: "C",
  inductor: "L",
  voltage_source: "V",
  current_source: "I",
  ground: "GND",
};

function formatValue(placed: Placed): string {
  switch (placed.kind) {
    case "resistor":
      return placed.value >= 1000
        ? `${placed.value / 1000} kΩ`
        : `${placed.value} Ω`;
    case "capacitor":
      return `${(placed.value * 1e6).toFixed(1)} μF`;
    case "inductor":
      return `${(placed.value * 1e3).toFixed(1)} mH`;
    case "voltage_source":
      return `${placed.value} V`;
    case "current_source":
      return `${(placed.value * 1e3).toFixed(1)} mA`;
    case "ground":
      return "";
  }
}

interface Props {
  placed: Placed;
  solved: Solved | null;
  pending: Pin | null;
  selected: boolean;
  onPinClick: (pin: Pin) => void;
  onStartDrag: (event: PointerEvent<HTMLDivElement>) => void;
  onDelete: () => void;
}

export function ComponentBox({
  placed,
  solved,
  pending,
  selected,
  onPinClick,
  onStartDrag,
  onDelete,
}: Props) {
  const pins = Array.from({ length: PINS[placed.kind] }, (_, index) => ({
    component: placed.id,
    index,
  }));

  return (
    <div
      className={cn(
        "absolute select-none rounded-md border-2 bg-card text-xs shadow-sm",
        selected ? "border-primary" : "border-border",
      )}
      style={{
        left: placed.x,
        top: placed.y,
        width: BOX_WIDTH,
        height: BOX_HEIGHT,
      }}
      onPointerDown={onStartDrag}
      onClick={(event) => event.stopPropagation()}
    >
      <div className="pointer-events-none flex h-full flex-col items-center justify-center">
        <span className="font-medium">{LABEL[placed.kind]}</span>
        {placed.kind !== "ground" && (
          <span className="text-muted-foreground">{formatValue(placed)}</span>
        )}
      </div>

      {pins.map((pin) => {
        const centre = pinPosition(placed, pin.index);
        const volts = solved ? pinVoltage(solved, pin) : Number.NaN;
        const waiting = pending?.component === pin.component && pending.index === pin.index;

        return (
          <button
            key={pin.index}
            type="button"
            className={cn(
              "absolute rounded-full border-2 border-primary",
              waiting ? "bg-primary" : "bg-background",
            )}
            style={{
              left: centre.x - placed.x - PIN_RADIUS,
              top: centre.y - placed.y - PIN_RADIUS,
              width: PIN_RADIUS * 2,
              height: PIN_RADIUS * 2,
            }}
            title={
              Number.isNaN(volts)
                ? pinKey(pin)
                : `${pinKey(pin)}: ${volts.toFixed(3)} V`
            }
            onPointerDown={(event) => event.stopPropagation()}
            onClick={(event) => {
              event.stopPropagation();
              onPinClick(pin);
            }}
          />
        );
      })}

      {selected && (
        <button
          type="button"
          className="absolute -right-2 -top-2 h-5 w-5 rounded-full border bg-background text-[10px] leading-none"
          title="delete"
          onPointerDown={(event) => event.stopPropagation()}
          onClick={(event) => {
            event.stopPropagation();
            onDelete();
          }}
        >
          x
        </button>
      )}
    </div>
  );
}