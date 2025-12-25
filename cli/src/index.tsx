#!/usr/bin/env bun
import React from "react";
import { render } from "ink";
import App from "./components/App.js";

const host = process.argv[2] || "esp32-thermostat.local";
const port = parseInt(process.argv[3] || "8080", 10);

render(<App host={host} port={port} />);
