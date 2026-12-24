use crate::helpers::*;
use crate::ids::VGER_THE_INTRUDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// V'Ger, the Intruder: Flying
// Whenever V'Ger enters or attacks, choose one —
// • Look at target opponent's hand, then draw a card.
// • Creatures your opponents control get -1/-0 until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VGER_THE_INTRUDER,
        "V'Ger, the Intruder",
        "{6}{U}",
        &["Construct"],
        5,
        7,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            None,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
                        Effect::draw(1),
                    ]),
                ),
                (
                    vec![],
                    // Rule 611.2c: the creatures there as it resolves.
                    Effect::UntilYourNextTurn(Box::new(pump_all(
                        opponents_creatures(),
                        Amount::Fixed(-1),
                    ))),
                ),
            ],
            false,
        )
        .with_text("Whenever V'Ger enters or attacks, choose one —"),
    )
}
