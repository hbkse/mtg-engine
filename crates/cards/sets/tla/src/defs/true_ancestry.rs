use crate::helpers::*;
use crate::ids::TRUE_ANCESTRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// True Ancestry: Return up to one target permanent card from your graveyard to your hand.
// Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRUE_ANCESTRY, "True Ancestry", "{1}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![
                TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control()).optional(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                create_clue(),
            ]),
        )
}
