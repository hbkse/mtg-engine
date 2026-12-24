use crate::helpers::*;
use crate::ids::ROOM_OF_REFUGE;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Room of Refuge: This land enters tapped. As it enters, choose a color. {T}: Add one mana of the chosen color. {5}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROOM_OF_REFUGE, "Room of Refuge")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::ChosenColor {
            count: 1.into(),
        })))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("{5}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a sorcery."),
        )
}
