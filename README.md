# Unicron

**Distributed AI infrastructure orchestration**

Unicron is an experimental infrastructure orchestration system written in Rust, designed to coordinate AI inference workloads across heterogeneous computing environments through a lightweight, centralised architecture.

The project aims to simplify the management of distributed computing resources, inference servers and model deployment without relying on heavyweight orchestration frameworks.

## Motivation

Running AI workloads across multiple devices introduces several infrastructure challenges:

- Fragmented computing resources across different hardware architectures.
- Manual configuration and management of inference servers.
- Limited visibility into device availability and resource utilisation.
- Inefficient allocation of models to available hardware.

Unicron aims to address these challenges through a unified coordination layer.

## Architecture

Unicron is organised as a modular Cargo workspace consisting of three independent crates.

```mermaid
flowchart TD
    A[Unicron Daemon] -->|Serialisation| B[JSON Message]
    B -->|TCP Stream| C[Unicron Coordinator]
    C -->|Deserialisation| D[Device Information]
    E[Shared Protocol] -.-> A
    E -.-> C
```

### Coordinator

`unicron-coordinator`

The central communication component responsible for receiving device information.

The current implementation establishes a TCP listener, accepts a daemon connection, reads a newline-delimited JSON message and deserialises it into a structured device representation.

### Daemon

`unicron-daemon`

A lightweight component intended to run on individual computing devices.

The daemon retrieves basic host information, constructs a device representation and transmits it to the coordinator over TCP.

### Protocol

`unicron-protocol`

A shared library defining the data structures used for communication between Unicron components.

The protocol currently defines a serialisable `Device` structure, ensuring a consistent data representation across the coordinator and daemon.

## Technology

| Technology | Purpose |
|---|---|
| Rust | Systems programming and memory safety |
| Cargo Workspaces | Modular dependency and build management |
| TCP/IP | Communication between components |
| Serde | Structured data serialisation |
| JSON | Human-readable communication format |

## Getting Started

### Prerequisites

- Rust
- Cargo
- A system providing the `hostname` command

### Build

```bash
git clone https://github.com/sattachey/unicron.git
cd unicron
cargo build --workspace
```

### Start the coordinator

```bash
cargo run -p unicron-coordinator
```

### Start the daemon

In a separate terminal:

```bash
cargo run -p unicron-daemon
```

The coordinator receives and displays the daemon's device information.

Example output:

```text
Coordinator listening
Daemon connected from 127.0.0.1:56890
Registered device: HADES
Operating system: linux
Address: 127.0.0.1
Status: true
```

## Development Status

Unicron is currently an early-stage proof of concept.

- [x] Modular Rust workspace
- [x] Shared communication protocol
- [x] Basic host information retrieval
- [x] TCP communication
- [x] JSON serialisation and deserialisation
- [x] Initial device information exchange
- [ ] Persistent coordinator listener
- [ ] Concurrent daemon connections
- [ ] Dynamic device registry
- [ ] Device health monitoring
- [ ] Hardware resource discovery
- [ ] Inference server lifecycle management
- [ ] HTTP gateway
- [ ] Workload routing
- [ ] Automated resource allocation
- [ ] Inference performance monitoring

## Current Limitations

The current implementation operates over the local loopback interface and processes a single daemon connection before terminating.

Device addresses and availability states are currently statically assigned. Persistent registration, remote communication, authentication and dynamic resource monitoring remain under development.

## Design Principles

- **Modularity:** Separate communication, coordination and device-level responsibilities.
- **Efficiency:** Minimise infrastructure overhead and unnecessary dependencies.
- **Interoperability:** Support heterogeneous computing environments through a shared communication protocol.
- **Reliability:** Prioritise predictable system behaviour and explicit error handling.
- **Extensibility:** Establish a foundation for increasingly sophisticated orchestration capabilities.

## Project Status

Actively under development as an independent exploration of distributed systems, systems programming and AI infrastructure engineering.
