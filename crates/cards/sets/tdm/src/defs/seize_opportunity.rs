use crate::helpers::*;
use crate::ids::SEIZE_OPPORTUNITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Seize Opportunity: Choose one —
// • Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
// • Up to two target creatures each get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEIZE_OPPORTUNITY, "Seize Opportunity", "{2}{R}").modal(vec![
        (vec![], may_play_top(2, None, PlayUntil::EndOfYourNextTurn)),
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        ),
    ])
}
