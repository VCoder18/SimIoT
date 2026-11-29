import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ReactFlow,
  Controls,
  Background,
  BackgroundVariant,
  ConnectionMode,
  useNodesState,
  useEdgesState,
  addEdge,
  type Connection,
  type Edge,
  type Node,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { Button } from "@/components/ui/button";
import { CircuitNode } from "@/components/CircuitNode";
import "./App.css";

const nodeTypes = { circuit: CircuitNode };

type Element =
  | { kind: "resistor"; a: number; b: number; r: number }
  | { kind: "capacitor"; a: number; b: number; c: number }
  | { kind: "voltage_source"; a: number; b: number; v: number };

type Netlist = { num_nodes: number; elements: Element[] };

export default function App() {
  const [nodes, , onNodesChange] = useNodesState<Node>([
    { id: "n0", type: "circuit", position: { x: 60, y: 180 }, data: { label: "GND (0)" } },
    { id: "n1", type: "circuit", position: { x: 280, y: 60 }, data: { label: "Node 1" } },
    { id: "n2", type: "circuit", position: { x: 280, y: 300 }, data: { label: "Node 2" } },
  ]);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([]);
  const [result, setResult] = useState<string>("");

  const onConnect = useCallback((c: Connection) => {
    setEdges((eds) =>
      addEdge({ ...c, animated: true, style: { stroke: "#22c55e", strokeWidth: 3, opacity: 1 } }, eds)
    );
  }, [setEdges]);

  const solve = async () => {
    const idToIndex: Record<string, number> = {};
    nodes.forEach((n, i) => (idToIndex[n.id] = i));

    const elements: Element[] = edges.map((e) => ({
      kind: "resistor",
      a: idToIndex[e.source!],
      b: idToIndex[e.target!],
      r: 1000,
    }));

    elements.push({ kind: "voltage_source", a: 1, b: 0, v: 10 });

    const netlist: Netlist = { num_nodes: nodes.length, elements };
    try {
      const volts = await invoke<number[]>("solve_netlist", { netlist });
      setResult(volts.map((v, i) => `Node ${i}: ${v.toFixed(3)} V`).join("   |   "));
    } catch (e) {
      console.error("Error solving circuit:", e);
      setResult("Error: " + String(e));
    }
  };

  return (
    <div className="flex h-screen w-screen flex-col bg-background text-foreground">
      <header className="flex items-center gap-3 border-b px-4 py-2">
        <h1 className="text-lg font-semibold">SimIoT</h1>
        <Button onClick={solve} size="sm">Solve</Button>
        <span className="text-sm text-muted-foreground">{result}</span>
      </header>

      <div className="relative min-h-0 flex-1 bg-muted">
        <ReactFlow
          nodes={nodes}
          edges={edges}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          onConnect={onConnect}
          nodeTypes={nodeTypes}
          connectionMode={ConnectionMode.Loose}
          fitView
          style={{ width: "100%", height: "100%" }}
          className="bg-muted"
        >
          <Background variant={BackgroundVariant.Dots} gap={20} size={1.5} color="#94a3b8" />
          <Controls />
        </ReactFlow>
      </div>
    </div>
  );
}
