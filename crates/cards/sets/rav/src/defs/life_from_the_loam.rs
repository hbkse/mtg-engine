use crate::ids::LIFE_FROM_THE_LOAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Life from the Loam: Return up to three target land cards from your graveyard to your hand.
// Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIFE_FROM_THE_LOAM, "Life from the Loam", "{1}{G}")
        .spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )
                .up_to(Amount::Fixed(3)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::dredge(3))
}
