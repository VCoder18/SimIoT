import { Handle, Position, type NodeProps } from "@xyflow/react";

export function CircuitNode({ data }: NodeProps) {
  return (
    <div
      className="rounded-md border-2 border-primary bg-card px-4 py-2 text-xs text-card-foreground shadow-md"
      style={{ minWidth: 80, textAlign: "center" }}
    >
      <Handle
        type="target"
        position={Position.Left}
        className="!h-3 !w-3 !border-2 !border-primary !bg-background"
      />
      <div>{String(data.label)}</div>
      { data.value ? <div className="text-muted-foreground">{String(data.value)}</div> : null }
      <Handle
        type="source"
        position={Position.Right}
        className="!h-3 !w-3 !border-2 !border-primary !bg-background"
      />
    </div>
  );
}
