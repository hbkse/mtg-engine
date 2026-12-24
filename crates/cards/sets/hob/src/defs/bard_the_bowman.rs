use crate::ids::BARD_THE_BOWMAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bard the Bowman: Reach
// Whenever you draw your second card each turn, put a +1/+1 counter on target creature. It gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARD_THE_BOWMAN,
        "Bard the Bowman",
        "{1}{W}{U}",
        &["Human", "Archer"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, put a +1/+1 counter on target creature. It gains lifelink until end of turn."),
    )
}
