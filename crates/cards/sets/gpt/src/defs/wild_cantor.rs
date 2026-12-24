use crate::helpers::*;
use crate::ids::WILD_CANTOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Wild Cantor: ({R/G} can be paid with either {R} or {G}.)
// Sacrifice this creature: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_CANTOR,
        "Wild Cantor",
        "{R/G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeThis],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
