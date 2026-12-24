use crate::helpers::*;
use crate::ids::SPLINTER_RADICAL_RAT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splinter, Radical Rat: If a triggered ability of a Ninja creature you control triggers, that ability triggers an additional time.
// {1}{U}: Target Ninja can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLINTER_RADICAL_RAT,
        "Splinter, Radical Rat",
        "{1}{W/B}{W/B}",
        &["Mutant", "Ninja", "Rat"],
        2,
        4,
    )
    .legendary()
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: creatures_you_control().subtype("Ninja"),
        cause: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Ninja"),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}{U}: Target Ninja can't be blocked this turn."),
    )
}
