use crate::helpers::*;
use crate::ids::SURGICAL_SUITE_HOSPITAL_ROOM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surgical Suite // Hospital Room
// Surgical Suite: When you unlock this door, return target creature card with mana value 3 or less from your graveyard to the battlefield.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Hospital Room: Whenever you attack, put a +1/+1 counter on target attacking creature.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = SURGICAL_SUITE_HOSPITAL_ROOM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Surgical Suite", "{1}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::object(
                        creature_card_in_your_graveyard().max_mana_value(3),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                )
                .with_text("When you unlock this door, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
            ),
        CardDefinition::enchantment(id, "Hospital Room", "{3}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                )
                .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature."),
            ),
    )
}
