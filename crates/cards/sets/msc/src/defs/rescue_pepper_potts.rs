use crate::helpers::*;
use crate::ids::RESCUE_PEPPER_POTTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rescue, Pepper Potts: Flash
// Flying
// When Rescue enters, return up to one other target artifact or creature you control to its owner's hand. If it was an artifact, put a +1/+1 counter on Rescue.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESCUE_PEPPER_POTTS, "Rescue, Pepper Potts", "{1}{U}", &["Human", "Hero"], 2, 1)
.also_type(CardType::Artifact)
.legendary()
.with_keywords(&[Keyword::Flash, Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::object(artifact_or_creature().you_control()).other().optional()],
    Effect::seq(vec![
        Effect::ReturnToHand(Objects::Target(0)).named("returned"),
        // Judged as it last existed on the battlefield (608.2h).
        Effect::when(
            Condition::Matches {
                what: Objects::named("returned"),
                filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            },
            Effect::plus_one_counters_on_self(1),
        ),
    ]),
).with_text("When Rescue enters, return up to one other target artifact or creature you control to its owner's hand. If it was an artifact, put a +1/+1 counter on Rescue."))
}
