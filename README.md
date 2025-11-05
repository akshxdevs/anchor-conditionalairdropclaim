# Conditional Airdrop

This Anchor-based Solana program enables conditional token airdrop claims by verifying defined criteria before releasing tokens. Built with Rust and TypeScript, it simplifies secure, on-chain airdrop distribution with flexible eligibility logic and deployment tools.
## Table of Contents

- [Features](#features)
- [Architecture](#architecture)
- [Getting Started](#getting-started)
- [Program Structure](#program-structure)
- [Testing](#testing)
- [Contributing](#contributing)
- [License](#license)

---

## Features

- **Conditional Airdrops:** Tokens are released only when pre-defined on-chain or off-chain conditions are satisfied.
- **Custom Claim Logic:** Supports flexible criteria such as time-based unlocks, whitelists, or external event triggers.
- **Secure Verification:** Ensures only eligible users can claim using Anchor’s built-in validation and access control.
- **Treasury Integration:** Unclaimed or leftover tokens can be redirected to a designated treasury account.
- **Claim Tracking:** Records and manages claim status for every participant to prevent duplicate claims.
- **Upgradeable Program:** Designed with Anchor framework for secure, versioned, and maintainable Solana smart contracts.
- **Solana Native:** Fully compliant with SPL tokens and integrates seamlessly with the Solana ecosystem.

## Architecture

- **Solana Program (Rust):** Implements the conditional airdrop logic, including initialization, eligibility checks, and claim execution.
- **Anchor Framework:** Provides structured account validation, PDA management, and secure CPI (Cross-Program Invocation) handling.
- **SPL Token Program:** Manages token transfers for successful claims and treasury updates.
- **On-chain State Accounts:** Store user eligibility data, claim status, and program configuration.
- **Off-chain Triggers (Optional):** External oracles or scripts can feed dynamic conditions to determine claim eligibility.
- 
## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Node.js & npm](https://nodejs.org/)
- [Anchor CLI](https://project-serum.github.io/anchor/getting-started/installation.html)

### Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/prince981620/anchor-conditionalairdropclaim.git
   cd anchor-conditionalairdropclaim
   ```

2. **Install dependencies:**
   ```bash
   npm install
   ```

3. **Build the Solana program:**
   ```bash
   anchor build
   ```

4. **Configure your localnet:**
   ```bash
   solana-test-validator
   # In another terminal
   anchor deploy
   ```

5. **Run tests:**
   ```bash
   anchor test
   ```

## Program Structure

### Key Instructions

- **initialize:** Sets up the conditional airdrop configuration, including admin authority, token mint, treasury, and claim conditions.
- **update_conditions:** Allows the admin to modify eligibility logic, claim period, or distribution parameters.
- **claim:** Enables eligible users to claim their tokens once the predefined conditions are satisfied.
- **close_claim:** Cleans up the program accounts after the claim period ends and transfers remaining tokens to the treasury.

### Key Accounts

- **AirdropConfig:** Stores the overall airdrop settings such as authority, token mint, condition parameters, and treasury account.
- **UserClaim:** Tracks each user’s eligibility, claim status, and claimed amount to prevent duplicate claims.
- **Treasury:** Holds the airdrop pool and collects any unclaimed tokens after expiration.
- **ConditionOracle (Optional):** Stores or links to off-chain or external data used for dynamic eligibility checks.

### Technologies Used

Solana (Rust, Anchor)
- **@solana/web3.js** (tests, client interactions)
- **@coral-xyz/anchor** (tests, scripts)
- **SPL Token** (token transfers and account management)
- **Pyth or Custom Oracle (Optional)** For feeding off-chain or event-based conditions to the program

## Testing

- Tests are written using TypeScript and Anchor’s Mocha test framework.
- Example test: tests/conditional-airdrop-claim.ts demonstrates initialization, configuration updates, condition setup, and token claiming flow.

## Contributing

PRs and Issues are welcome! Please open an issue to discuss any major changes before submitting a pull request.

1. Fork the repo.
2. Create your feature branch (`git checkout -b feature/my-feature`).
3. Commit your changes (`git commit -am 'Add new feature'`).
4. Push to the branch (`git push origin feature/my-feature`).
5. Open a Pull Request.

## License

This project is open source. Please include a license file for your preferred open source license.

---

**Repository:** [akshxdevs/anchor-conditionalairdropclaim](https://github.com/akshxdevs/anchor-conditionalairdropclaim)
