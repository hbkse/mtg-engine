use crate::ids::RECONSTRUCT_HISTORY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reconstruct History: Return up to one target artifact card, up to one target enchantment card, up to one target instant card, up to one target sorcery card, and up to one target planeswalker card from your graveyard to your hand.
// Exile Reconstruct History.
pub fn card() -> CardDefinition {
    let card_of = |t: CardType| {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(t)).optional()
    };
    CardDefinition::sorcery(RECONSTRUCT_HISTORY, "Reconstruct History", "{2}{R}{W}").spell(
        vec![
            card_of(CardType::Artifact),
            card_of(CardType::Enchantment).separate_word(),
            card_of(CardType::Instant).separate_word(),
            card_of(CardType::Sorcery).separate_word(),
            card_of(CardType::Planeswalker).separate_word(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
