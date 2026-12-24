use crate::helpers::*;
use crate::ids::WAR_BALLOON;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// War Balloon: Flying
// {1}: Put a fire counter on this Vehicle.
// As long as this Vehicle has three or more fire counters on it, it's an artifact creature.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAR_BALLOON, "War Balloon", "{2}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{1}"))],
                vec![],
                put_counters(Objects::This, named("fire"), 1),
            )
            .with_text("{1}: Put a fire counter on this Vehicle."),
        )
        // Rule 205.1b: it stays an artifact and becomes a creature too.
        .with_ability(self_static(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("fire")),
                },
                n: 3,
            },
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                },
            },
        ))
        .with_ability(Ability::crew(3))
}
