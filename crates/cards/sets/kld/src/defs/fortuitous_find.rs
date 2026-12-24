use crate::ids::FORTUITOUS_FIND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fortuitous Find: Choose one or both —
// • Return target artifact card from your graveyard to your hand.
// • Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let card_of = |t: CardType| {
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().with_type(t),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
    };
    CardDefinition::sorcery(FORTUITOUS_FIND, "Fortuitous Find", "{2}{B}")
        // Rule 700.2d: "choose one or both".
        .modal_choose(
            2,
            false,
            vec![card_of(CardType::Artifact), card_of(CardType::Creature)],
        )
        .choosing_at_least(1)
}
