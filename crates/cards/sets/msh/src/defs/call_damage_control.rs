use crate::ids::CALL_DAMAGE_CONTROL;
use mtg_engine_core::card::{CardDefinition, CardType, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Call Damage Control: Choose up to two. Return those cards from your graveyard to your hand.
// • Target artifact card.
// • Target creature card.
// • Target enchantment card.
// • Target land card.
pub fn card() -> CardDefinition {
    let mode = |t: CardType| {
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control().with_type(t),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
    };
    CardDefinition::sorcery(CALL_DAMAGE_CONTROL, "Call Damage Control", "{1}{G}")
        // Rule 700.2d: "choose up to two".
        .modal_choose(
            2,
            false,
            vec![
                mode(Artifact),
                mode(Creature),
                mode(Enchantment),
                mode(Land),
            ],
        )
        .choosing_at_least(0)
}
