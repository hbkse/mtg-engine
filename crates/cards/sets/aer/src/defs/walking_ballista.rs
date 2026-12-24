use crate::helpers::*;
use crate::ids::WALKING_BALLISTA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Walking Ballista: This creature enters with X +1/+1 counters on it.
// {4}: Put a +1/+1 counter on this creature.
// Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_BALLISTA,
        "Walking Ballista",
        "{X}{X}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{4}: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Remove a +1/+1 counter from this creature: It deals 1 damage to any target."),
    )
}
