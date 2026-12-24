use crate::helpers::*;
use crate::ids::KEEN_GLIDEMASTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Keen Glidemaster: {2}{U}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEN_GLIDEMASTER,
        "Keen Glidemaster",
        "{1}{U}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{2}{U}: Target creature gains flying until end of turn."),
    )
}
