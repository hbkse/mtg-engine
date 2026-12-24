use crate::helpers::*;
use crate::ids::PRISMITE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Prismite: {2}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRISMITE, "Prismite", "{2}", &["Golem"], 2, 1)
        .also_type(Artifact)
        .with_ability(mana_ability(
            vec![mana("{2}")],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
