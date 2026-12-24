use crate::helpers::*;
use crate::ids::LIONS_EYE_DIAMOND;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Lion's Eye Diamond: Discard your hand, Sacrifice this artifact: Add three mana of any one color. Activate only as an instant.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIONS_EYE_DIAMOND, "Lion's Eye Diamond", "{0}").with_ability(
        mana_ability(
            vec![Cost::DiscardHand, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            }),
        )
        .activate_only_as_instant(),
    )
}
