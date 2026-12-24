use crate::ids::OUTMANEUVER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Outmaneuver: X target blocked creatures assign their combat damage this turn as though they weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTMANEUVER, "Outmaneuver", "{X}{R}")
        // Rule 510.1c.
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().with(Predicate::Blocked))
                    .exactly(Amount::X),
            ],
            Effect::rule_about(
                Objects::EachTarget,
                StaticAbility::as_though_unblocked_forced,
            ),
        )
}
