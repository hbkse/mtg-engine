use crate::helpers::*;
use crate::ids::KELSINKO_RANGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kelsinko Ranger: {1}{W}: Target green creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELSINKO_RANGER,
        "Kelsinko Ranger",
        "{W}",
        &["Human", "Ranger"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{1}{W}: Target green creature gains first strike until end of turn."),
    )
}
