use crate::helpers::*;
use crate::ids::VETERAN_CATHAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Veteran Cathar: {3}{W}: Target Human gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_CATHAR,
        "Veteran Cathar",
        "{1}{G}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Human"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("{3}{W}: Target Human gains double strike until end of turn."),
    )
}
