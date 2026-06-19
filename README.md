# conference_sponsor

## Project Title
conference_sponsor

## Project Description
Conference sponsorship today is a mess of spreadsheets, email chains and unverifiable promises. Organizers chase logos, sponsors worry they will be forgotten, and attendees have no way to know who actually backed the event. `conference_sponsor` is a Soroban smart contract that turns the sponsorship workflow into a single, public, tamper-proof ledger: an organizer registers an event with named tiers, sponsors pledge to a tier, the organizer marks each deliverable as fulfilled, and anyone can read the live state of the event on chain. No real XLM is moved in this demo, but the contract uses Stellar's authentication and storage primitives exactly the way a production sponsorship dApp would.

## Project Vision
The long-term goal is a fully on-chain sponsorship marketplace where conferences of any size — from local meetups to global summits — can publish their sponsorship packages, receive pledges, and prove to attendees and other sponsors that promised perks (logo placement, talk slots, booth space) were actually delivered. By making every pledge and every fulfillment a publicly auditable event, the contract aims to build trust between organizers and the brands that fund them, and to lower the barrier for new sponsors to participate without lengthy legal paperwork.

## Key Features
- **Tiered event creation** — the organizer defines named tiers (e.g. `gold`, `silver`, `bronze`) and the pledged amount for each tier in a single transaction.
- **Authenticated pledges** — sponsors call `pledge` and sign the transaction with their Freighter wallet; each address can pledge once per event, and each tier slot is exclusive.
- **Deliverable fulfillment tracking** — the organizer calls `mark_fulfilled` to flip a sponsor's pledge to delivered, creating a permanent on-chain record that the perk was honored.
- **Sponsor self-service cancellation** — sponsors can cancel their own pledge at any time before fulfillment, with no organizer involvement required.
- **Read-only view helpers** — `is_sponsor` and `get_event_total` let any client query the live state of an event without sending a transaction.
- **Event deactivation** — events carry an `active` flag so organizers can close registration once the conference is live.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** work dApp — see `contracts/conference_sponsor/src/lib.rs` for the full conference_sponsor business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<CA2PU73BHIRYXYIDUXNSWS2PVZ6PW5KFWJBRB4U4ZKM7UVXOB3EEAU4G>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/0c51566a6e7d30c476b5db352059b373ba4f9e93d3ecee5cf301041db1eb5dc1>`



## Future Scope
- **Real asset transfers** — wire the contract to a Stellar asset (USDC or a custom sponsorship token) so `pledge` actually escrows the pledged amount and `mark_fulfilled` releases it to the organizer.
- **Multi-sponsor tiers** — relax the one-sponsor-per-tier rule and let multiple sponsors co-fund a single tier, with proportional deliverable weighting.
- **Off-chain deliverable proofs** — accept a hash of off-chain evidence (signed invoice, posted tweet, uploaded logo asset) so fulfillment is verifiable by third parties.
- **Sponsor reputation score** — derive a public reputation for each address from their history of fulfilled pledges across all events, exposed through a Soroban view function.
- **Frontend dashboard** — a small React + Freighter UI that lists events, shows tier occupancy and live totals, and lets organizers and sponsors invoke the contract in a few clicks.
- **Refund logic on cancellation** — when a sponsor cancels before fulfillment, automatically refund any escrowed tokens and emit a public `cancelled` event for indexing.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `conference_sponsor` (work)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
