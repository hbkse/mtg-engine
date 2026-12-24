use crate::helpers::*;
use crate::ids::FANTASTIC_ELASTICITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fantastic Elasticity: Choose one —
// • Return target nonland permanent to its owner's hand.
// • Return target instant or sorcery card from your graveyard to your hand.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FANTASTIC_ELASTICITY, "Fantastic Elasticity", "{2}{U}")
        .with_keywords(&[Keyword::Rebound])
        .modal(vec![
            (
                vec![TargetSpec::object(nonland_permanent())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ])
}
