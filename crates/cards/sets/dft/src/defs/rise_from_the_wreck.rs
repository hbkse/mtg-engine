use crate::helpers::*;
use crate::ids::RISE_FROM_THE_WRECK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rise from the Wreck: Return up to one target creature card, up to one target Mount card, up to one target Vehicle card, and up to one target creature card with no abilities from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let in_graveyard = || ObjectFilter::card_in_graveyard().you_control();
    CardDefinition::sorcery(RISE_FROM_THE_WRECK, "Rise from the Wreck", "{2}{G}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
            TargetSpec::object(in_graveyard().subtype("Mount"))
                .optional()
                .separate_word(),
            TargetSpec::object(in_graveyard().subtype("Vehicle"))
                .optional()
                .separate_word(),
            // Rule 113.1: a card's printed abilities.
            TargetSpec::object(creature_card_in_your_graveyard().with_no_abilities())
                .optional()
                .separate_word(),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
