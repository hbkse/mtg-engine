use crate::helpers::*;
use crate::ids::RYDIAS_RETURN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Rydia's Return: Choose one —
// • Creatures you control get +3/+3 until end of turn.
// • Return up to two target permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RYDIAS_RETURN, "Rydia's Return", "{3}{G}{G}").modal(vec![
        (vec![], pump_team(3, 3)),
        (
            vec![
                TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own())
                    .up_to(Amount::Fixed(2)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
