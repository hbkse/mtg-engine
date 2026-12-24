use crate::helpers::*;
use crate::ids::VAULT_112_SADISTIC_SIMULATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vault 112: Sadistic Simulation: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Tap up to one target creature and put a stun counter on it. You get {E}{E} (two energy counters).
// III — Pay any amount of {E}. If you paid one or more {E} this way, shuffle your library, then exile that many cards from the top. You may play one of those cards without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::saga(VAULT_112_SADISTIC_SIMULATION, "Vault 112: Sadistic Simulation", "{2}{U}{R}").with_ability(Ability::chapter(&[1, 2], vec![TargetSpec::creature().optional()], Effect::seq(vec![tap_and_stun(Objects::Target(0)), Effect::energy(PlayerRef::Controller, 2)])).with_text("I, II — Tap up to one target creature and put a stun counter on it. You get {E}{E} (two energy counters).")).with_ability(Ability::chapter(&[3], vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::AnyAmountOfEnergy, then: Some(Box::new(Effect::seq(vec![
 Effect::Shuffle { player: PlayerRef::Controller },
 Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::X) }).named("exiled"),
 // Rule 608.2g: played while this resolves.
 // "One of those cards", which may be a land (305.1).
 Effect::cast_any_number(Objects::named("exiled"), true).playing_lands().cast_up_to(1),
 ]))), otherwise: None }).with_text("III — Pay any amount of {E}. If you paid one or more {E} this way, shuffle your library, then exile that many cards from the top. You may play one of those cards without paying its mana cost."))
}
