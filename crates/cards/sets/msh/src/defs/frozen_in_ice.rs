use crate::helpers::*;
use crate::ids::FROZEN_IN_ICE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Frozen in Ice: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature loses all abilities and can't become untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FROZEN_IN_ICE,
        "Frozen in Ice",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBecomeUntapped,
    }))
}
