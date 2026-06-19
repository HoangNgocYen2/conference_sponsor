#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, Map, Symbol};

/// On-chain record of a single conference sponsorship event.
/// `tiers` maps a tier name (e.g. `gold`, `silver`, `bronze`) to the
/// pledged amount in the smallest unit of the organizer's accounting.
#[derive(Clone)]
#[contracttype]
pub struct Event {
    pub organizer: Address,
    pub name_hash: BytesN<32>,
    pub date: u64,
    pub tiers: Map<Symbol, u32>,
    pub active: bool,
}

/// Per-sponsor pledge record for a single event. The sponsor `Address`
/// itself is the storage key, so it is intentionally not duplicated here.
#[derive(Clone)]
#[contracttype]
pub struct Pledge {
    pub tier: Symbol,
    pub amount: u32,
    pub delivered: bool,
    pub cancelled: bool,
}

const EVENTS: &str = "events";
const SPONSORS: &str = "sponsors";
const DELIVERABLES: &str = "deliverables";

#[contract]
pub struct ConferenceSponsor;

#[contractimpl]
impl ConferenceSponsor {
    /// Create a new conference event with a set of sponsorship tiers.
    ///
    /// The `organizer` must authorize the call. The `event_id` must be
    /// unique. `name_hash` is a 32-byte hash of the human-readable event
    /// name (kept off-chain to save ledger space). `date` is a unix
    /// timestamp. `tiers` maps tier symbols to the pledge amount, e.g.
    /// `{ gold: 10_000, silver: 5_000, bronze: 1_000 }`.
    pub fn create_event(
        env: Env,
        organizer: Address,
        event_id: Symbol,
        name_hash: BytesN<32>,
        date: u64,
        tiers: Map<Symbol, u32>,
    ) {
        organizer.require_auth();

        let mut events: Map<Symbol, Event> = env
            .storage()
            .instance()
            .get(&EVENTS)
            .unwrap_or_else(|| Map::new(&env));

        if events.contains_key(event_id.clone()) {
            panic!("event already exists");
        }

        let event = Event {
            organizer: organizer.clone(),
            name_hash,
            date,
            tiers,
            active: true,
        };
        events.set(event_id.clone(), event);
        env.storage().instance().set(&EVENTS, &events);

        // Initialize empty sponsor map for this event.
        let mut sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        sponsors.set(event_id.clone(), Map::new(&env));
        env.storage().instance().set(&SPONSORS, &sponsors);

        // Initialize empty deliverable map for this event.
        let mut deliverables: Map<Symbol, Map<Symbol, Address>> = env
            .storage()
            .instance()
            .get(&DELIVERABLES)
            .unwrap_or_else(|| Map::new(&env));
        deliverables.set(event_id, Map::new(&env));
        env.storage().instance().set(&DELIVERABLES, &deliverables);
    }

    /// Pledge a sponsorship to a named tier of an event.
    ///
    /// The `sponsor` must authorize the call. Each address can pledge at
    /// most once per event, and each tier slot is exclusive (one sponsor
    /// per tier per event) so the deliverable map is unambiguous. The
    /// pledge amount is read from the event's tier definition; no real
    /// asset transfer happens on chain in this demo contract.
    pub fn pledge(env: Env, sponsor: Address, event_id: Symbol, tier: Symbol) {
        sponsor.require_auth();

        let events: Map<Symbol, Event> = env
            .storage()
            .instance()
            .get(&EVENTS)
            .unwrap_or_else(|| Map::new(&env));
        let event = events.get(event_id.clone()).expect("event not found");
        if !event.active {
            panic!("event is not active");
        }
        let amount = event.tiers.get(tier.clone()).expect("tier not found");

        // The tier symbol also serves as the deliverable identifier, so
        // there is exactly one deliverable per tier per event.
        let deliverable_key = tier.clone();

        let mut sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        let mut event_sponsors = sponsors
            .get(event_id.clone())
            .unwrap_or_else(|| Map::new(&env));

        if event_sponsors.contains_key(sponsor.clone()) {
            panic!("sponsor already pledged");
        }

        let pledge = Pledge {
            tier: tier.clone(),
            amount,
            delivered: false,
            cancelled: false,
        };
        event_sponsors.set(sponsor.clone(), pledge);
        sponsors.set(event_id.clone(), event_sponsors);
        env.storage().instance().set(&SPONSORS, &sponsors);

        // Reserve the tier slot for this sponsor so mark_fulfilled can
        // resolve deliverable_hash -> sponsor unambiguously.
        let mut deliverables: Map<Symbol, Map<Symbol, Address>> = env
            .storage()
            .instance()
            .get(&DELIVERABLES)
            .unwrap_or_else(|| Map::new(&env));
        let mut event_dels = deliverables
            .get(event_id.clone())
            .unwrap_or_else(|| Map::new(&env));
        if event_dels.contains_key(deliverable_key.clone()) {
            panic!("tier already taken by another sponsor");
        }
        event_dels.set(deliverable_key, sponsor);
        deliverables.set(event_id, event_dels);
        env.storage().instance().set(&DELIVERABLES, &deliverables);
    }

    /// Organizer marks a sponsor's deliverable as fulfilled.
    ///
    /// The `organizer` must authorize the call and must match the event's
    /// organizer. `deliverable_hash` is the tier symbol the sponsor
    /// originally pledged to (e.g. `gold`). The matching sponsor's pledge
    /// is flipped to `delivered = true`; a cancelled or already-fulfilled
    /// pledge is rejected.
    pub fn mark_fulfilled(
        env: Env,
        organizer: Address,
        event_id: Symbol,
        deliverable_hash: Symbol,
    ) {
        organizer.require_auth();

        let events: Map<Symbol, Event> = env
            .storage()
            .instance()
            .get(&EVENTS)
            .unwrap_or_else(|| Map::new(&env));
        let event = events.get(event_id.clone()).expect("event not found");
        if event.organizer != organizer {
            panic!("not the event organizer");
        }
        if !event.active {
            panic!("event is not active");
        }

        let deliverables: Map<Symbol, Map<Symbol, Address>> = env
            .storage()
            .instance()
            .get(&DELIVERABLES)
            .unwrap_or_else(|| Map::new(&env));
        let event_dels = deliverables
            .get(event_id.clone())
            .unwrap_or_else(|| Map::new(&env));
        let sponsor = event_dels
            .get(deliverable_hash)
            .expect("deliverable not pledged");

        let mut sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        let mut event_sponsors = sponsors
            .get(event_id.clone())
            .unwrap_or_else(|| Map::new(&env));
        let mut pledge = event_sponsors
            .get(sponsor.clone())
            .expect("pledge not found");

        if pledge.cancelled {
            panic!("pledge was cancelled");
        }
        if pledge.delivered {
            panic!("deliverable already fulfilled");
        }

        pledge.delivered = true;
        event_sponsors.set(sponsor, pledge);
        sponsors.set(event_id, event_sponsors);
        env.storage().instance().set(&SPONSORS, &sponsors);
    }

    /// Sponsor cancels their own pledge before it is fulfilled.
    ///
    /// The `sponsor` must authorize the call. Once a deliverable has been
    /// marked fulfilled the pledge is locked and cannot be cancelled.
    /// A cancelled pledge does not contribute to `get_event_total`.
    pub fn cancel(env: Env, sponsor: Address, event_id: Symbol) {
        sponsor.require_auth();

        let mut sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        let mut event_sponsors = sponsors
            .get(event_id.clone())
            .unwrap_or_else(|| Map::new(&env));
        let mut pledge = event_sponsors
            .get(sponsor.clone())
            .expect("pledge not found");

        if pledge.delivered {
            panic!("deliverable already fulfilled");
        }

        pledge.cancelled = true;
        event_sponsors.set(sponsor, pledge);
        sponsors.set(event_id, event_sponsors);
        env.storage().instance().set(&SPONSORS, &sponsors);
    }

    /// View helper: returns true iff `sponsor` currently holds an active
    /// (non-cancelled) pledge on `event_id`.
    pub fn is_sponsor(env: Env, event_id: Symbol, sponsor: Address) -> bool {
        let sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        let event_sponsors = sponsors
            .get(event_id)
            .unwrap_or_else(|| Map::new(&env));
        match event_sponsors.get(sponsor) {
            Some(p) => !p.cancelled,
            None => false,
        }
    }

    /// View helper: total amount currently raised for `event_id`,
    /// summing every non-cancelled pledge's tier amount.
    pub fn get_event_total(env: Env, event_id: Symbol) -> u32 {
        let sponsors: Map<Symbol, Map<Address, Pledge>> = env
            .storage()
            .instance()
            .get(&SPONSORS)
            .unwrap_or_else(|| Map::new(&env));
        let event_sponsors = sponsors
            .get(event_id)
            .unwrap_or_else(|| Map::new(&env));

        let mut total: u32 = 0;
        for (_, pledge) in event_sponsors.iter() {
            if !pledge.cancelled {
                total = total.checked_add(pledge.amount).expect("overflow");
            }
        }
        total
    }
}
