use crate::ids::MIGHT_OF_OLD_KROSA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Might of Old Krosa: Target creature gets +2/+2 until end of turn. If you cast this spell during your main phase, that creature gets +4/+4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_OF_OLD_KROSA, "Might of Old Krosa", "{G}").spell(
        vec![TargetSpec::creature()],
        // Rule 601.2: judged as it was cast.
        Effect::if_else(
            Condition::WhenCast(Box::new(Condition::All(vec![
                Condition::YourTurn,
                Condition::Any(vec![
                    Condition::DuringStep(Step::PrecombatMain),
                    Condition::DuringStep(Step::PostcombatMain),
                ]),
            ]))),
            Effect::pump(0, 4, 4),
            Effect::pump(0, 2, 2),
        ),
    )
}
