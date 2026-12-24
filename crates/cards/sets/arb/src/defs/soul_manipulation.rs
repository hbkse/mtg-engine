use crate::helpers::*;
use crate::ids::SOUL_MANIPULATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Manipulation: Choose one or both —
// • Counter target creature spell.
// • Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_MANIPULATION, "Soul Manipulation", "{1}{U}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::spell().with_type(CardType::Creature),
                    )],
                    Effect::counter(0),
                ),
                (
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
