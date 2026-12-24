use crate::ids::TRITON_TACTICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Triton Tactics: Up to two target creatures each get +0/+3 until end of turn. Untap those creatures. At this turn's next end of combat, tap each creature that was blocked by one of those creatures this turn and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRITON_TACTICS, "Triton Tactics", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(3),
            },
            Effect::Untap(Objects::EachTarget),
            Effect::call("those", Objects::EachTarget),
            // Rules 603.7b / 509.1h: this turn's next end of combat.
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::seq(vec![
                    Effect::call(
                        "remembered",
                        Objects::Matching(
                            ObjectFilter::creature().blocked_by(
                                ObjectFilter::creature().among(Objects::named("those")),
                            ),
                        ),
                    ),
                    Effect::Tap(Objects::named("remembered")),
                    Effect::doesnt_untap_during_next_untap_step(Objects::named("remembered"), None),
                ]),
            )
            .this_turn(),
        ]),
    )
}
