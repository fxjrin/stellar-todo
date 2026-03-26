# Stellar Todo DApp

**Stellar Todo DApp** - Blockchain-Based Decentralized Task Management System

## Project Description

Stellar Todo DApp is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, transparent platform for managing personal tasks directly on the blockchain. The contract ensures multi-user support with proper ownership verification, allowing users to create, manage, and track their todos in a trustless environment.

The system allows users to create todos, toggle completion status, and delete tasks. Each todo is uniquely identified and owned by a specific address, ensuring data security and proper access control through blockchain-based authentication.

## Project Vision

Our vision is to revolutionize personal productivity in the digital age by:

- **Decentralizing Task Management**: Moving todo lists from centralized servers to a global, distributed blockchain
- **Ensuring Ownership**: Empowering users to have complete control over their tasks with cryptographic proof of ownership
- **Guaranteeing Transparency**: Providing a permanent, auditable record of tasks and completions
- **Enhancing Security**: Leveraging blockchain authentication to protect personal tasks from unauthorized access
- **Building Trustless Systems**: Creating a platform where task ownership and permissions are guaranteed by code

We envision a future where digital productivity tools are truly personal and sovereign, empowering individuals with complete autonomy over their task management.

## Key Features

### 1. **Multi-User Todo Management**

- Create todos with title and description
- Each todo is owned by a specific user address
- Automated ID generation for unique identification
- Persistent storage on the Stellar blockchain

### 2. **Smart Ownership Control**

- Only todo owners can modify or delete their tasks
- Blockchain-based authentication with `require_auth()`
- Ownership verification on every sensitive operation
- Protection against unauthorized access

### 3. **Task Completion Tracking**

- Toggle completion status (complete ↔️ incomplete)
- Track task progress with boolean flags
- Easy status updates with a single function call
- Real-time synchronization with blockchain state

### 4. **Efficient Data Retrieval**

- Fetch todos for specific users
- Get all todos (admin/testing purpose)
- Structured data representation for easy frontend integration
- Quick access to user-specific task collections

### 5. **Secure Deletion**

- Remove specific todos using their unique IDs
- Only owners can delete their own todos
- Permanent removal from contract storage
- Immediate update of the todo list after deletion

### 6. **Stellar Network Integration**

- Leverages the high speed and low cost of Stellar
- Built using the modern Soroban Smart Contract SDK (v25.3.0)
- Scalable architecture for growing task collections
- Interoperable with other Stellar-based services

## Contract Details

- Contract Address (Testnet): CAWNKZJXGUGXH2TSRO6GLZSKPZNEMMOXWRC7HHKKQBRSCKVJNBNEVCFN
- Explorer: https://stellar.expert/explorer/testnet/contract/CAWNKZJXGUGXH2TSRO6GLZSKPZNEMMOXWRC7HHKKQBRSCKVJNBNEVCFN
  ![alt text](screenshot.png)

## Smart Contract Functions

### 1. `create_todo(owner: Address, title: String, description: String)`
Create a new todo item
- **Parameters:**
  - `owner`: Address of the todo owner (requires auth)
  - `title`: Todo title
  - `description`: Todo description
- **Returns:** Success message
- **Auth Required:** Yes

### 2. `get_user_todos(user: Address)`
Get all todos for a specific user
- **Parameters:**
  - `user`: Address of the user
- **Returns:** Vector of todos owned by the user
- **Auth Required:** No

### 3. `toggle_todo(user: Address, id: u64)`
Toggle completion status of a todo
- **Parameters:**
  - `user`: Address of the todo owner (requires auth)
  - `id`: Todo ID to toggle
- **Returns:** Success/error message
- **Auth Required:** Yes
- **Ownership Check:** Yes

### 4. `delete_todo(user: Address, id: u64)`
Delete a todo (only owner can delete)
- **Parameters:**
  - `user`: Address of the todo owner (requires auth)
  - `id`: Todo ID to delete
- **Returns:** Success/error message
- **Auth Required:** Yes
- **Ownership Check:** Yes

### 5. `get_all_todos()`
Get all todos from all users (for admin/testing)
- **Parameters:** None
- **Returns:** Vector of all todos
- **Auth Required:** No

## Deployment Guide

### Prerequisites

1. **Install Stellar CLI**
   ```bash
   cargo install --locked stellar-cli
   ```

2. **Install Rust & Cargo**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. **Add WASM target**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

### Step-by-Step Deployment

#### 1. Generate & Fund Your Account (Testnet)

```bash
# Generate new keypair and fund with testnet XLM
stellar keys generate YOUR_NAME --network testnet --fund
```

This will:
- Create a new keypair saved in `~/.config/stellar/identity/YOUR_NAME.toml`
- Fund it with 10,000 testnet XLM from the faucet

#### 2. Build the Contract

```bash
# Navigate to project root
cd stellar-workshop-starter

# Build the contract
stellar contract build
```

Expected output:
```
✅ Build Complete
   Wasm File: target/wasm32v1-none/release/todo.wasm
   Wasm Hash: b88ca98c34f1fc1086824b72df88dcf0a0a27e60e63d51db9d1a75621892fd67
   Exported Functions: 5 found
     • create_todo
     • delete_todo
     • get_all_todos
     • get_user_todos
     • toggle_todo
```

#### 3. Deploy to Testnet

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/todo.wasm \
  --source-account YOUR_NAME \
  --network testnet
```

Save the returned **Contract ID** - you'll need it!

#### 4. Test the Contract

**Create a Todo:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source-account YOUR_NAME \
  --network testnet \
  -- create_todo \
  --owner <YOUR_ADDRESS> \
  --title "First Todo" \
  --description "My first blockchain todo"
```

**Get Your Todos:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source-account YOUR_NAME \
  --network testnet \
  -- get_user_todos \
  --user <YOUR_ADDRESS>
```

**Toggle Todo:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source-account YOUR_NAME \
  --network testnet \
  -- toggle_todo \
  --user <YOUR_ADDRESS> \
  --id <TODO_ID>
```

**Delete Todo:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source-account YOUR_NAME \
  --network testnet \
  -- delete_todo \
  --user <YOUR_ADDRESS> \
  --id <TODO_ID>
```

### Deploy to Mainnet

**⚠️ Warning:** Mainnet deployment costs real XLM!

1. **Generate Mainnet Account:**
   ```bash
   stellar keys generate mainnet-account --network mainnet
   # Fund it with real XLM from an exchange
   ```

2. **Deploy:**
   ```bash
   stellar contract deploy \
     --wasm target/wasm32v1-none/release/todo.wasm \
     --source-account mainnet-account \
     --network mainnet
   ```

**Estimated Costs:**
- Deployment: ~1-3 XLM (one-time)
- Per transaction: ~0.00001-0.0001 XLM
- Storage rent: ~1-5 XLM/year

## Technical Stack

- **Blockchain:** Stellar (Soroban)
- **Smart Contract SDK:** Soroban SDK v25.3.0
- **Language:** Rust (Edition 2021)
- **Build Target:** wasm32v1-none
- **Storage:** Instance Storage (persistent)

## Project Structure

```
contracts/notes/
├── src/
│   ├── lib.rs          # Main contract code
│   └── test.rs         # Contract tests
├── Cargo.toml          # Rust dependencies
└── target/             # Build output
```

## Future Scope

### Short-Term Enhancements

1. **Due Dates**: Add deadline tracking for todos with timestamp validation
2. **Priority Levels**: Implement priority flags (high, medium, low) for task management
3. **Categories/Tags**: Add tagging system for better organization
4. **Pagination**: Implement efficient pagination for large todo lists
5. **Map Storage**: Optimize storage using Map instead of Vec for O(1) lookups

### Medium-Term Development

6. **Shared Todos**: Implement multi-signature requirements for collaborative task management
   - Shared access for multiple addresses
   - Permission-based editing (owner, editor, viewer)
   - Activity history tracking
7. **Recurring Tasks**: Support for recurring todos (daily, weekly, monthly)
8. **Subtasks**: Nested todo structure for complex task breakdown
9. **Notifications**: Off-chain integration for deadline reminders
10. **Task Dependencies**: Link todos with dependencies (Task B requires Task A completion)

### Long-Term Vision

11. **Cross-Chain Integration**: Sync todos across multiple blockchain networks
12. **Decentralized Frontend**: Host UI on IPFS or Arweave
13. **Reputation System**: Track and reward productive users
14. **AI Integration**: Smart task suggestions and auto-categorization
15. **Privacy Layers**: End-to-end encryption for sensitive tasks
16. **Team Management**: Organization-level todo management with roles

### Enterprise Features

17. **Project Management**: Full-featured project tracking with milestones
18. **Time Tracking**: Log time spent on each task
19. **Reporting Dashboard**: Analytics and productivity insights
20. **API Gateway**: RESTful API for third-party integrations
21. **Mobile SDK**: Native mobile app integration
22. **Audit Logging**: Immutable audit trail for compliance

## Security Features

- ✅ **Authorization Checks**: Every sensitive operation requires `require_auth()`
- ✅ **Ownership Verification**: Users can only modify their own todos
- ✅ **Address-Based Access Control**: Blockchain-level authentication
- ✅ **Immutable Audit Trail**: All operations recorded on blockchain
- ✅ **No Centralized Database**: Data stored directly on Stellar network

## Testing

Run contract tests:
```bash
cd contracts/notes
cargo test
```

## Troubleshooting

**Build fails:**
- Ensure Rust is updated: `rustup update`
- Check WASM target: `rustup target list --installed`

**Deploy fails:**
- Verify account has funds: `stellar account show YOUR_NAME --network testnet`
- Check network connectivity
- Ensure WASM file exists in `target/wasm32v1-none/release/`

**Authorization errors:**
- Make sure you're using the correct source account
- Verify the address matches the todo owner

## License

MIT License

---

**Stellar Todo DApp** - Manage Your Tasks on the Blockchain ✅
