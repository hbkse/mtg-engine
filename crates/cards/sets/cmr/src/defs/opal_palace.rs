use crate::helpers::*;
use crate::ids::OPAL_PALACE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Opal Palace: {T}: Add {C}.
// {1}, {T}: Add one mana of any color in your commander's color identity. If you spend this mana to cast your commander, it enters with a number of additional +1/+1 counters on it equal to the number of times it's been cast from the command zone this game.
pub fn card() -> CardDefinition {
    let commander = || ObjectFilter::spell().commander().you_own();
    CardDefinition::land(OPAL_PALACE, "Opal Palace")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                // Rule 903.4f: without a commander it adds no mana (the ruling).
                mana: ManaProduce::CommanderColorIdentity,
                restriction: None,
                // Rules 106.6 / 400.7a / 614.1c: the spell gains "this enters
                // with ...". Ruling: this casting counts too, if it's from
                // the command zone.
                rider: Some(ManaRider::SpellGainsAbility {
                    spells: commander(),
                    ability: Box::new(Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::CountEvents {
                            event: EventFilter::cast(
                                Who::You,
                                commander().same_card_as(Objects::This),
                            )
                            .from(FilterZone::Command),
                            window: Window::ThisGame,
                        },
                        condition: None,
                    })),
                }),
                persistent: false,
            },
        ))
}
