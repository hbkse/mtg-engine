use crate::ids::INFINITE_COURSEWORK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Infinite Coursework: Enchant creature. When this Aura enters, tap enchanted creature. It becomes unprepared. Enchanted creature loses all abilities and doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INFINITE_COURSEWORK,
        "Infinite Coursework",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::Unprepare(Objects::Attached),
        ]))
        .with_text("When this Aura enters, tap enchanted creature. It becomes unprepared."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            ..Default::default()
        },
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: mtg_engine_core::ability::Restriction::DoesntUntap,
    }))
}
