use crate::helpers::*;
use crate::ids::DIAMOND_LION;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Diamond Lion: {T}, Discard your hand, Sacrifice this creature: Add three mana of any one color. Activate only as an instant.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIAMOND_LION, "Diamond Lion", "{2}", &["Cat"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            mana_ability(
                vec![Cost::Tap, Cost::DiscardHand, Cost::SacrificeThis],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 3,
                }),
            )
            .activate_only_as_instant(),
        )
}
