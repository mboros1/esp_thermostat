import { Socket } from "net";
import { EventEmitter } from "events";
import {
  StateUpdateNotificationSchema,
  JsonRpcResponseSchema,
  type ThermostatState,
  type SetTargetTempRequest,
  type SetDeadbandRequest,
  type GetConfigRequest,
} from "@thermostat/protocol";

export class ThermostatClient extends EventEmitter {
  private socket: Socket;
  private buffer = "";
  private nextId = 1;
  private pendingRequests = new Map<
    number,
    { resolve: Function; reject: Function }
  >();

  constructor(host: string, port: number) {
    super();
    this.socket = new Socket();

    this.socket.on("data", (data) => {
      this.buffer += data.toString();
      this.processBuffer();
    });

    this.socket.on("error", (err) => {
      this.emit("error", err);
    });

    this.socket.on("close", () => {
      this.emit("disconnected");
    });

    this.socket.connect(port, host, () => {
      this.emit("connected");
    });
  }

  private processBuffer() {
    const lines = this.buffer.split("\n");
    this.buffer = lines.pop() || "";

    for (const line of lines) {
      if (!line.trim()) continue;

      try {
        const json = JSON.parse(line);

        // Try parsing as state_update notification
        const stateUpdate = StateUpdateNotificationSchema.safeParse(json);
        if (stateUpdate.success) {
          this.emit("state", stateUpdate.data.params as ThermostatState);
          continue;
        }

        // Try parsing as JSON-RPC response
        const response = JsonRpcResponseSchema.safeParse(json);
        if (response.success && "id" in response.data) {
          const pending = this.pendingRequests.get(Number(response.data.id));
          if (pending) {
            this.pendingRequests.delete(Number(response.data.id));
            if ("error" in response.data && response.data.error) {
              pending.reject(new Error(response.data.error.message));
            } else {
              pending.resolve(response.data.result);
            }
          }
          continue;
        }

        console.error("Unrecognized message:", json);
      } catch (err) {
        console.error("Failed to parse message:", err);
      }
    }
  }

  async setTargetTemp(temp: number): Promise<void> {
    const request: SetTargetTempRequest = {
      jsonrpc: "2.0",
      method: "set_target_temp",
      params: { temp },
      id: this.nextId++,
    };

    return this.sendRequest(request);
  }

  async setDeadband(
    lower_deadband: number,
    upper_deadband: number
  ): Promise<void> {
    const request: SetDeadbandRequest = {
      jsonrpc: "2.0",
      method: "set_deadband",
      params: { lower_deadband, upper_deadband },
      id: this.nextId++,
    };

    return this.sendRequest(request);
  }

  async getConfig(): Promise<any> {
    const request: GetConfigRequest = {
      jsonrpc: "2.0",
      method: "get_config",
      id: this.nextId++,
    };

    return this.sendRequest(request);
  }

  private sendRequest(request: any): Promise<any> {
    return new Promise((resolve, reject) => {
      this.pendingRequests.set(Number(request.id), { resolve, reject });

      this.socket.write(JSON.stringify(request) + "\n");

      setTimeout(() => {
        if (this.pendingRequests.has(Number(request.id))) {
          this.pendingRequests.delete(Number(request.id));
          reject(new Error("Request timeout"));
        }
      }, 5000);
    });
  }

  close() {
    this.socket.end();
  }
}
