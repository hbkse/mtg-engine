use crate::helpers::*;
use crate::ids::STARRY_EYED_SKYRIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starry-Eyed Skyrider: Flying
// Whenever this creature attacks, another target creature you control gains flying until end of turn.
// Attacking tokens you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARRY_EYED_SKYRIDER,
        "Starry-Eyed Skyrider",
        "{2}{W}",
        &["Human", "Scout"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, another target creature you control gains flying until end of turn."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().token(true).attacking(),
        Keyword::Flying,
    ))
}
