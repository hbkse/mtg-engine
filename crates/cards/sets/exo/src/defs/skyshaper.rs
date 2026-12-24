use crate::helpers::*;
use crate::ids::SKYSHAPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Skyshaper: Sacrifice this artifact: Creatures you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYSHAPER, "Skyshaper", "{2}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
        )
        .with_text("Sacrifice this artifact: Creatures you control gain flying until end of turn."),
    )
}
