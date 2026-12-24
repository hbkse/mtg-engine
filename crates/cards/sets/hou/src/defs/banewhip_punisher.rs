use crate::helpers::*;
use crate::ids::BANEWHIP_PUNISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Banewhip Punisher: When this creature enters, you may put a -1/-1 counter on target creature.
// {B}, Sacrifice this creature: Destroy target creature that has a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANEWHIP_PUNISHER,
        "Banewhip Punisher",
        "{2}{B}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(put_counters(
                    Objects::Target(0),
                    CounterKind::MinusOneMinusOne,
                    1,
                )),
            },
        )
        .with_text("When this creature enters, you may put a -1/-1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{B}, Sacrifice this creature: Destroy target creature that has a -1/-1 counter on it.",
        ),
    )
}
