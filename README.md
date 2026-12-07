# SavingGoal — Student Savings Tracker

## Project Title
SavingGoal — Student Savings Tracker

## Project Description
SavingGoal is a Soroban smart contract for recording progress toward a personal savings target. Each address owns one goal with a name, target, recorded balance, and closed status. Only the owner can change their goal, while anyone can read it. Amounts are accounting units recorded by the contract; the contract does not custody or transfer XLM or tokens.

## Project Vision
Help students build a transparent savings habit and learn how owner authorization, persistent storage, and financial rules work on Stellar.

## Key Features
- Create a named goal with a positive target; one goal per owner.
- Record additional savings with overflow protection.
- Record withdrawals without allowing a negative balance.
- Close a goal only when its target is reached; closed goals remain immutable.
- Read any goal's current state without requiring the owner's signature.

## Usage Instructions
Run commands in PowerShell from the repository root. Install Rust, target `wasm32v1-none`, Stellar CLI 30.0.1, and the Windows C++ build tools if using a new machine.

```powershell
cargo test --locked -j 2
stellar contract build
```

The workspace keeps the course template's directory and crate name, so the WASM is `target/wasm32v1-none/release/hello_world.wasm`.

On the prepared computer, reuse local Testnet identity `student`. On a new computer, create your own Testnet identity using `stellar keys generate student --network testnet --fund`.

Deploy a new instance when you change code:

```powershell
stellar contract deploy --wasm target/wasm32v1-none/release/hello_world.wasm --source-account student --network testnet --alias saving-goal
```

The deployed demonstration is listed below. Its `student` goal is already closed after testing the full lifecycle. Use a different owner or deploy a fresh contract to repeat the write flow.

```powershell
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- create_goal --owner student --name Laptop --target 1000
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- add_savings --owner student --amount 700
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- withdraw_savings --owner student --amount 200
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- add_savings --owner student --amount 500
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- close_goal --owner student
stellar contract invoke --id CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM --source-account student --network testnet -- get_goal --owner student
```

Contract error codes: `1 InvalidAmount`, `2 InvalidName`, `3 AlreadyExists`, `4 NotFound`, `5 Closed`, `6 InsufficientBalance`, `7 TargetNotReached`, `8 ArithmeticOverflow`. Owner authorization failures are enforced by the Soroban host. A name must contain 1–64 UTF-8 bytes.

## Future Scope
- Allow several goals per owner with explicit IDs.
- Add authenticated event history and a student-friendly web interface.
- Explore real token deposits in a separately reviewed version.
- Add tools to maintain persistent-entry lifetimes.

## Technology Stack
- Rust 1.100.1 and soroban-sdk 29.0.1.
- Stellar Testnet and Stellar CLI 30.0.1.
- WebAssembly target `wasm32v1-none`.
- Native integration tests for authorization, isolation, lifecycle, invalid inputs, and overflow.

## Contract Detail
Contract ID: CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM

Deployer: GCCOUOSKM7RSL7O7JSYWI6KFYTGMOSFOJT6P3XFN33JN2RE7RFBGIKNE

Network: Stellar Testnet

[View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CBJR2C4ZREZPBOMRVPLM2AIU4MMQRRUQXV2FRJLXANC4FOJ7Q4NDPUMM)

![Contract on Stellar Expert](image.jpg)

Testnet can reset. Goal records follow the network's storage lifetime rules. A closed goal cannot be deleted or replaced in this version.

