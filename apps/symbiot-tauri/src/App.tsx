import { useState, useCallback } from "react";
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
import type { Element, Netlist } from "./lib/netlist";
import { runTransient, solveDc } from "./lib/solver";
import "./App.css";

const nodeTypes = { circuit: CircuitNode };

export default function App() {
  const [nodes, setNodes, onNodesChange] = useNodesState<Node>([
    { id: "n0", type: "circuit", position: { x: 60, y: 180 }, data: { label: "GND (0)" } },
    { id: "n1", type: "circuit", position: { x: 280, y: 60 }, data: { label: "Node 1" } },
    { id: "n2", type: "circuit", position: { x: 280, y: 300 }, data: { label: "Node 2" } },
  ]);

  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([]);
  const [result, setResult] = useState<string>("");
  const [selectedNode, setSelectedNode] = useState<string | null>(null);
  const [editValue, setEditValue] = useState<string>("");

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
      const volts = await solveDc(netlist);
      setResult(volts.map((v, i) => `Node ${i}: ${v.toFixed(3)} V`).join("   |   "));
    } catch (e) {
      console.error("Error solving circuit:", e);
      setResult("Error: " + String(e));
    }
  };

  const handleRunTransient = async () => {
    const idToIndex: Record<string, number> = {};
    nodes.forEach((n, i) => (idToIndex[n.id] = i));
    const elements: Element[] = edges.map((e) => ({
      kind: "resistor", a: idToIndex[e.source!], b: idToIndex[e.target!], r: 1000
    }));
    elements.push({ kind: "voltage_source", a: 1, b: 0, v: 10 });
    elements.push({ kind: "capacitor", a: 2, b: 0, c: 1e-6 });
    const netlist: Netlist = { num_nodes: nodes.length, elements };
    try {
      const res = await runTransient(netlist, 1e-4, 100);
      const last = res[res.length - 1];
      setResult(`Transient done. Final: ${last.map((v, i) => `Node ${i}: ${v.toFixed(3)} V`).join("   |   ")}`);
    } catch (e) {
      console.error("Error running transient analysis:", e);
      setResult("Error: " + String(e));
    }
  }

  const addNode = (label: string) => {
    const id = `n${nodes.length}`;
    setNodes((nds) => [
      ...nds,
      { id, type: "circuit", position: { x: 100 + nodes.length * 40, y: 100 + nodes.length * 40 }, data: { label, value: "" } }
    ]);
  }

  const updateNode = () => {
    if (!selectedNode) return;
    setNodes((nds) =>
      nds.map((n) => (n.id === selectedNode ? { ...n, data: { ...n.data, label: editValue || n.data.label } } : n))
    );
  };

  return (
    <div className="flex h-screen w-screen flex-col bg-background text-foreground">
      <header className="flex items-center gap-3 border-b px-4 py-2">
        <h1 className="text-lg font-semibold">SymbIoT</h1>
        <div className="flex gap-1">
          <Button onClick={() => addNode("Resistor")} size="sm" variant="outline">+ R</Button>
          <Button onClick={() => addNode("Capacitor")} size="sm" variant="outline">+ C</Button>
          <Button onClick={() => addNode("Inductor")} size="sm" variant="outline">+ L</Button>
          <Button onClick={() => addNode("Voltage Source")} size="sm" variant="outline">+ V</Button>
        </div>
        <Button onClick={solve} size="sm">Solve</Button>
        <Button onClick={handleRunTransient} size="sm" variant="outline">Run Transient</Button>
        <span className="text-sm text-muted-foreground">{result}</span>
      </header>

      {selectedNode && (
        <div className="flex items-center gap-2 border-b px-4 py-2 bg-muted/50">
          <span className="text-sm font-medium">Selected: {selectedNode}</span>
          <input
            className="rounded border px-2 py-1 text-sm"
            value={editValue}
            onChange={(e) => setEditValue(e.target.value)}
            placeholder="Edit label"
          />
          <Button onClick={updateNode} size="sm">Update</Button>
          <Button onClick={() => setSelectedNode(null)} size="sm" variant="ghost">Deselect</Button>
        </div>
      )}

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
          onNodeClick={(_, node) => { setSelectedNode(node.id); setEditValue(String(node.data.label ?? "")); }}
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
