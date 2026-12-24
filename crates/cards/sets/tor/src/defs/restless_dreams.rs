use crate::helpers::*;
use crate::ids::RESTLESS_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Restless Dreams: As an additional cost to cast this spell, discard X cards.
// Return X target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTLESS_DREAMS, "Restless Dreams", "{B}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
