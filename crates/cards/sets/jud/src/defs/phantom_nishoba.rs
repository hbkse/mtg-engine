use crate::helpers::*;
use crate::ids::PHANTOM_NISHOBA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phantom Nishoba: Trample
// This creature enters with seven +1/+1 counters on it.
// Whenever this creature deals damage, you gain that much life.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_NISHOBA,
        "Phantom Nishoba",
        "{5}{G}{W}",
        &["Cat", "Beast", "Spirit"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(7)))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 1),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
    .with_ability(phantom_prevention())
}
