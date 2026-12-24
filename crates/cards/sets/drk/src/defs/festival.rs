use crate::ids::FESTIVAL;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Festival: Cast this spell only during an opponent's upkeep.
// Creatures can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FESTIVAL, "Festival", "{W}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::DuringStep(Step::Upkeep),
        ])))
        .spell(
            vec![],
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature()),
                Restriction::CantAttack,
            ),
        )
}
