use crate::ids::SORCERESS_QUEEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sorceress Queen: {T}: Target creature other than this creature has base power and toughness 0/2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORCERESS_QUEEN,
        "Sorceress Queen",
        "{1}{B}{B}",
        &["Human", "Wizard", "Sorcerer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature().other()],
            // Rule 613.4b: base power and toughness set in layer 7b.
            Effect::set_base_power_toughness(Objects::Target(0), Amount::Fixed(0), Amount::Fixed(2), true),
        )
        .with_text("{T}: Target creature other than this creature has base power and toughness 0/2 until end of turn."),
    )
}
