use crate::ids::SILVER_SABLE_MERCENARY_LEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silver Sable, Mercenary Leader: When Silver Sable enters, put a +1/+1 counter on another target creature.
// Whenever Silver Sable attacks, target modified creature you control gains lifelink until end of turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVER_SABLE_MERCENARY_LEADER,
        "Silver Sable, Mercenary Leader",
        "{2}{W}",
        &["Human", "Mercenary", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                count: 1.into(),
            },
        )
        .with_text("When Silver Sable enters, put a +1/+1 counter on another target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().modified(true),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("Whenever Silver Sable attacks, target modified creature you control gains lifelink until end of turn."),
    )
}
