use crate::helpers::*;
use crate::ids::DARU_STINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Daru Stinger: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Soldier card you reveal in your hand.)
// {T}: This creature deals damage equal to the number of +1/+1 counters on it to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARU_STINGER, "Daru Stinger", "{3}{W}", &["Soldier"], 1, 1)
        .with_ability(Ability::amplify(1))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: counters_on_this(CounterKind::PlusOnePlusOne),
                },
            )
            .with_text("{T}: This creature deals damage equal to the number of +1/+1 counters on it to target attacking or blocking creature."),
        )
}
