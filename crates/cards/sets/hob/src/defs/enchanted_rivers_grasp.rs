use crate::ids::ENCHANTED_RIVERS_GRASP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Enchanted River's Grasp: Enchant creature
// When this Aura enters, tap enchanted creature and remove all counters from it.
// Enchanted creature loses all abilities and doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENCHANTED_RIVERS_GRASP,
        "Enchanted River's Grasp",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::RemoveAllCounters(Objects::Attached),
        ]))
        .with_text(
            "When this Aura enters, tap enchanted creature and remove all counters from it.",
        ),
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
        restriction: Restriction::DoesntUntap,
    }))
}
