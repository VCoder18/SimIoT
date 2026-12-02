import { useRef, useState, type PointerEvent } from "react";

import { ComponentBox } from "@/components/ComponentBox";
import { Button } from "@/components/ui/button";
import { defaultPosition, pinPosition, type Placed } from "@/lib/geometry";
import {
  PINS,
  PREFIX,
  nextId,
  pinKey,
  pinVoltage,
  type Component,
  type Kind,
  type Pin,
  type Schematic,
  type Solved,
  type Wire,
} from "@/lib/schematic";

import { solveSchematic } from "@/lib/solver";

const DEFAULTS: Record<Kind, number> = {
  resistor: 1000,
  capacitor: 1e-6,
  inductor: 1e-3,
  voltage_source: 10,
  current_source: 1e-3,
  ground: 0,
};

const KINDS = Object.keys(DEFAULTS) as Kind[];

const NET_COLORS = [
  "#94a3b8",
  "#2563eb",
  "#16a34a",
  "#d97706",
  "#dc2626",
  "#7c3aed",
];

export default function App() {
  const canvas = useRef<HTMLDivElement>(null);
  const [placed, setPlaced] = useState<Placed[]>([]);
  const [wires, setWires] = useState<Wire[]>([]);
  const [pending, setPending] = useState<Pin | null>(null);
  const [drag, setDrag] = useState<{ id: string; dx: number; dy: number } | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [solved, setSolved] = useState<Solved | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Client pixels → canvas pixels. Boxes, dots and wires all share this space. */
  const toCanvas = (event: { clientX: number; clientY: number }) => {
    const rect = canvas.current?.getBoundingClientRect();
    return {
      x: event.clientX - (rect?.left ?? 0),
      y: event.clientY - (rect?.top ?? 0),
    };
  };

  const add = (kind: Kind) => {
    const id = nextId(kind, placed);
    setPlaced((items) => [
      ...items,
      { id, kind, value: DEFAULTS[kind], ...defaultPosition(items.length) },
    ]);
  };

  const setValue = (id: string, value: number) => {
    setPlaced((items) =>
      items.map((item) => (item.id === id ? { ...item, value } : item))
    );
    setSolved(null);
  };

  const remove = (id: string) => {
    setPlaced((items) => items.filter((item) => item.id !== id));
    setWires((list) =>
      list.filter((wire) => wire.a.component !== id && wire.b.component !== id)
    );
    setPending((pin) => (pin && pin.component === id ? null : pin));
    setSelected((curr) => (curr === id ? null : curr));
    setSolved(null);
  };

  const startDrag = (event: PointerEvent<HTMLDivElement>, item: Placed) => {
    event.stopPropagation();
    setSelected(item.id);
    const at = toCanvas(event);
    setDrag({ id: item.id, dx: at.x - item.x, dy: at.y - item.y });
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!drag) return;
    const at = toCanvas(event);
    setPlaced((items) =>
      items.map((item) =>
        item.id === drag.id
          ? { ...item, x: at.x - drag.dx, y: at.y - drag.dy }
          : item
      )
    );
  };

  const onPinClick = (pin: Pin) => {
    if (!pending) {
      setPending(pin);
      return;
    }
    if (pin.component === pending.component && pin.index === pending.index) {
      setPending(null);
      return;
    }
    setWires((list) => [...list, { a: pending, b: pin }]);
    setPending(null);
  };

  const run = async () => {
    const schematic: Schematic = {
      components: placed.map(({ id, kind, value }): Component => ({ id, kind, value })),
      wires,
    };
    try {
      setSolved(await solveSchematic(schematic));
      setError(null);
    } catch (reason) {
      setSolved(null);
      setError(String(reason));
    }
  };

  const selectedItem = placed.find((item) => item.id === selected);

  return (
    <div className="flex flex-col h-screen w-screen bg-background text-foreground">
      <header className="flex items-center gap-2 border-b px-4 py-2">
        <h1 className="mr-2 text-lg font-semibold">SymbIoT</h1>

        {KINDS.map((kind) => (
          <Button
            key={kind}
            size="sm"
            variant="outline"
            onClick={() => add(kind)}
          >
            + {PREFIX[kind].toUpperCase()}
          </Button>
        ))}

        <Button size="sm" onClick={run}>Run</Button>
        
        {selectedItem && (
          <label className="ml-2 flex items-center gap-2 text-sm">
            <span className="text-muted-foreground">{selectedItem.id}</span>
            <input
              type="number"
              step="any"
              className="w-32 rounded border px-2 py-1"
              value={selectedItem.value}
              disabled={selectedItem.kind === "ground"}
              onChange={(event) =>
                setValue(selectedItem.id, Number(event.target.value))
              }
            />
          </label>
        )}

        {error &&
          <span className="ml-2 text-sm text-destructive">{error}</span>
        }
      </header>

      <div
        ref={canvas}
        className="relative min-h-0 flex-1 overflow-hidden bg-muted"
        onPointerMove={onPointerMove}
        onPointerUp={() => setDrag(null)}
        onPointerLeave={() => setDrag(null)}
        onClick={() => {
          setSelected(null);
          setPending(null);
        }}
      >
        <svg className="pointer-events-none absolute inset-0 h-full w-full">
          {wires.map((wire, index) => {
            const a = placed.find((item) => item.id === wire.a.component);
            const b = placed.find((item) => item.id === wire.b.component);
            if (!a || !b) return null;

            const from = pinPosition(a, wire.a.index);
            const to = pinPosition(b, wire.b.index);
            const net = solved?.pin_to_net[pinKey(wire.a)];

            return (
              <line
                key={index}
                x1={from.x}
                y1={from.y}
                x2={to.x}
                y2={to.y}
                stroke={
                  net === undefined 
                  ? NET_COLORS[0]
                  : NET_COLORS[net % NET_COLORS.length]
                }
                strokeWidth={2}
              />
            );
          })}
        </svg>

        {placed.map((item) => (
          <ComponentBox
            key={item.id}
            placed={item}
            solved={solved}
            pending={pending}
            selected={selected === item.id}
            onPinClick={onPinClick}
            onStartDrag={(event) => startDrag(event, item)}
            onDelete={() => remove(item.id)}
          />
        ))}

        {solved && (
          <aside className="absolute right-3 top-3 w-52 rounded-md border bg-card p-2 text-xs shadow-sm">
            <div className="mb-1 font-medium">Pin voltages</div>
            {placed.flatMap((item) => (
              Array.from({ length: PINS[item.kind] }, (_, index) => {
                const pin: Pin = { component: item.id, index };
                return (
                  <div key={pinKey(pin)} className="flex justify-between">
                    <span className="text-muted-foreground">{pinKey(pin)}</span>
                    <span>{pinVoltage(solved, pin).toFixed(3)} V</span>
                  </div>
                );
              })
            ))}
          </aside>
        )}
      </div>
    </div>
  );
}
