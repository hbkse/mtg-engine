use crate::ids::AETHER_TIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aether Tide: As an additional cost to cast this spell, discard X creature cards.
// Return X target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AETHER_TIDE, "Aether Tide", "{X}{U}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardXMatching(
            ObjectFilter::card_in_hand().with_type(CardType::Creature),
        )))
        .spell(
            vec![TargetSpec::creature().exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
