use crate::helpers::*;
use crate::ids::IMMERSTURM_PREDATOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immersturm Predator: Flying. Whenever this creature becomes tapped, exile up to one target card from a graveyard and put a +1/+1 counter on this creature. Sacrifice another creature: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMMERSTURM_PREDATOR,
        "Immersturm Predator",
        "{2}{B}{R}",
        &["Vampire", "Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::becomes_tapped(ObjectFilter::attached_self()),
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::plus_one_counters_on_self(1),
        ]),
    ).with_text("Whenever this creature becomes tapped, exile up to one target card from a graveyard and put a +1/+1 counter on this creature."))
    .with_ability(Ability::activated(
        vec![Cost::SacrificeMatching(creatures_you_control().other())],
        vec![],
        Effect::seq(vec![
            Effect::gain_ability(Objects::This, *Box::new(Ability::Keyword(Indestructible))),
            Effect::Tap(Objects::This),
        ]),
    ).with_text("Sacrifice another creature: This creature gains indestructible until end of turn. Tap it."))
}
