use crate::helpers::*;
use crate::ids::ONE_CLOWN_BAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// One-Clown Band: {2}{R}: Target Robot gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONE_CLOWN_BAND,
        "One-Clown Band",
        "{1}{R}",
        &["Clown", "Robot", "Bard"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Robot"),
            )],
            Effect::pump(Objects::Target(0), 2, 0),
        )
        .with_text("{2}{R}: Target Robot gets +2/+0 until end of turn."),
    )
}
