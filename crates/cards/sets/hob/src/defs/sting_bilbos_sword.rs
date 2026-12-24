use crate::helpers::*;
use crate::ids::STING_BILBOS_SWORD;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sting, Bilbo's Sword: Flash
// When Sting enters, put a hone counter on Sting for each creature target opponent controls. Attach Sting to up to one target creature you control. (Each hone counter on an Equipment grants +1/+0 to equipped creature.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STING_BILBOS_SWORD, "Sting, Bilbo's Sword", "{2}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::opponent(),
                    TargetSpec::creature().you_control().optional().separate_word(),
                ],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::hone(),
                        count: count(ObjectFilter::creature().controlled_by_target(0)),
                    },
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(1),
                    },
                ]),
            )
            .with_text("When Sting enters, put a hone counter on Sting for each creature target opponent controls. Attach Sting to up to one target creature you control."),
        )
        .with_ability(Ability::equip("{3}"))
}
