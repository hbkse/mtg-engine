use crate::helpers::*;
use crate::ids::TEST_OF_IDENTITY;
use mtg_engine_core::ability::{Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Test of Identity: Choose one —
// • I Am Klingon — Target Klingon gets +1/+1 and gains double strike until end of turn.
// • I Am Starfleet — Discard a card. If you do, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEST_OF_IDENTITY, "Test of Identity", "{1}{R}").modal(vec![
        (
            // Rule 109.2: any permanent with the subtype Klingon.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Klingon"),
            )],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::ModifyPowerToughness {
                        power: 1,
                        toughness: 1,
                    },
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            ]),
        ),
        (
            vec![],
            // A mandatory discard, then check it happened.
            Effect::seq(vec![
                discard(1),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::discarded(Who::You),
                        window: Window::ThisResolution,
                    },
                    Effect::draw(2),
                ),
            ]),
        ),
    ])
}
