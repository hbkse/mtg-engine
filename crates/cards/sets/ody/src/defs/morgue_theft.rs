use crate::helpers::*;
use crate::ids::MORGUE_THEFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Morgue Theft: Return target creature card from your graveyard to your hand.
// Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORGUE_THEFT, "Morgue Theft", "{1}{B}")
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{4}{B}"))
}
