use crate::helpers::*;
use crate::ids::SALT_ROAD_QUARTERMASTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Salt Road Quartermasters: This creature enters with two +1/+1 counters on it.
// {2}{G}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SALT_ROAD_QUARTERMASTERS, "Salt Road Quartermasters", "{2}{G}", &["Human", "Soldier"], 1, 1)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{2}{G}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature."),
    )
}
