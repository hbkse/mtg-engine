use crate::helpers::*;
use crate::ids::LULU_STERN_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Lulu, Stern Guardian: Whenever an opponent attacks you, choose target creature attacking you. Put a stun counter on that creature.
// {3}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    // Rule 508.1b: attacking you, not a planeswalker you control or a battle
    // you protect.
    let attacking_you = || ObjectFilter::creature().attacking_player(ControllerFilter::You);
    CardDefinition::creature(LULU_STERN_GUARDIAN, "Lulu, Stern Guardian", "{2}{U}", &["Human", "Wizard"], 2, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 508.3e: once for the declaration.
            Trigger::attack_with(Who::Opponent, attacking_you(), 1),
            vec![TargetSpec::object(attacking_you())],
            put_counters(Objects::Target(0), stun(), 1),
        )
        .with_text("Whenever an opponent attacks you, choose target creature attacking you. Put a stun counter on that creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::Proliferate)
            .with_text("{3}{U}: Proliferate."),
    )
}
