use crate::helpers::*;
use crate::ids::LUX_ARTILLERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Lux Artillery: Whenever you cast an artifact creature spell, it gains sunburst. (It enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// At the beginning of your end step, if there are thirty or more counters among artifacts and creatures you control, this artifact deals 10 damage to each opponent.
pub fn card() -> CardDefinition {
    // Sunburst (rule 702.44a) is two abilities here, one for each kind of counter.
    let sunburst = CardDefinition::artifact_token("", &[]).sunburst().abilities;
    CardDefinition::artifact(LUX_ARTILLERY, "Lux Artillery", "{4}")
.with_ability(Ability::triggered(
    Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature).with(Predicate::Type(vec![CardType::Artifact]))),
    vec![],
    Effect::seq(sunburst.iter().map(|a| Effect::gain_ability(Objects::Triggering, a.clone())).collect()),
).with_text("Whenever you cast an artifact creature spell, it gains sunburst. (It enters with a +1/+1 counter on it for each color of mana spent to cast it.)"))
.with_ability(Ability::triggered_if(
    Trigger::your_end_step(),
    Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(artifact_or_creature().you_control()),
            what: Aggregate::TotalCountersOfAllKinds,
        },
        n: 30,
    },
    vec![],
    damage_each_opponent(10),
).with_text("At the beginning of your end step, if there are thirty or more counters among artifacts and creatures you control, this artifact deals 10 damage to each opponent."))
}
