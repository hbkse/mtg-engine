use crate::helpers::*;
use crate::ids::GOBLINS_OF_THE_FLARG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblins of the Flarg: Mountainwalk
// When you control a Dwarf, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLINS_OF_THE_FLARG,
        "Goblins of the Flarg",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Mountainwalk])
    .with_ability(
        Ability::triggered(
            Trigger::State(control_at_least(
                ObjectFilter::permanent().subtype("Dwarf"),
                1,
            )),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control a Dwarf, sacrifice this creature."),
    )
}
