use crate::helpers::*;
use crate::ids::HAUNTING_HYMN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Haunting Hymn: Target player discards two cards. If you cast this spell during your main phase, that player discards four cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAUNTING_HYMN, "Haunting Hymn", "{4}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(
            Condition::WhenCast(Box::new(Condition::All(vec![
                Condition::YourTurn,
                Condition::Any(vec![
                    Condition::DuringStep(Step::PrecombatMain),
                    Condition::DuringStep(Step::PostcombatMain),
                ]),
            ]))),
            discard_for(4, PlayerRef::Target(0)),
            discard_for(2, PlayerRef::Target(0)),
        ),
    )
}
