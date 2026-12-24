use crate::helpers::*;
use crate::ids::ECHOING_RETURN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Echoing Return: Return target creature card and all other cards with the same name as that card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECHOING_RETURN, "Echoing Return", "{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .same_name_as_target(0),
        )),
    )
}
