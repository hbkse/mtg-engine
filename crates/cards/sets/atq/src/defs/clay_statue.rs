use crate::helpers::*;
use crate::ids::CLAY_STATUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};

// Clay Statue: {2}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLAY_STATUE, "Clay Statue", "{4}", &["Golem"], 3, 1)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(vec![mana("{2}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{2}: Regenerate this creature."),
        )
}
