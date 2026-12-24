use crate::ids::NOSTALGIC_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nostalgic Dreams: As an additional cost to cast this spell, discard X cards.
// Return X target cards from your graveyard to your hand. Exile Nostalgic Dreams.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOSTALGIC_DREAMS, "Nostalgic Dreams", "{G}{G}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).exactly(Amount::X),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::exile(Objects::This),
            ]),
        )
}
