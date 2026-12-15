# User Manual

Learn how to use openDuT and its individual components.

## Connecting devices

To connect devices with openDuT, you create and deploy a cluster. A typical workflow is:

1. Connect the device to the peer (for example, connect an ECU to a Raspberry Pi running EDGAR).
2. Create a peer and configure its devices and network interfaces.
3. Create a cluster, assign the desired devices, and select a leader.
4. Deploy the cluster to provision the connection between the selected devices.

These steps can be performed using [LEA](lea/index.md) or [CLEO](cleo/index.md).

## Running a VIPER test

To run a test with VIPER, create and deploy a VIPER test. A typical workflow is:

1. Create a VIPER source that defines where the test source code is loaded from.
2. Create a VIPER test, select the VIPER source and the peer it should run on, and configure the required parameters.
3. Deploy the VIPER test to start the test run.

These steps can be performed using [LEA](lea/index.md) or [CLEO](cleo/index.md).

## Chapters

- **[CLEO](cleo/index.md)** — The command-line interface for interacting with CARL.
- **[LEA](lea/index.md)** — The web interface for managing peers, clusters, and devices.
- **[EDGAR](edgar/index.md)** — The edge agent running on peer devices.
- **[Hardware Setup](hardware-setup.md)** — Physical device wiring and network setup.
