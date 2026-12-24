use crate::helpers::*;
use crate::ids::GUSTRIDER_EXUBERANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gustrider Exuberant: Flying
// Sacrifice this creature: Creatures you control with power 5 or greater gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUSTRIDER_EXUBERANT,
        "Gustrider Exuberant",
        "{2}{W}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            // Rule 611.2c: the creatures as the ability resolves.
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().min_power(5)),
                Keyword::Flying,
            ),
        )
        .with_text("Sacrifice this creature: Creatures you control with power 5 or greater gain flying until end of turn."),
    )
}
