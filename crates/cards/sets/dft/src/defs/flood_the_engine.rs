use crate::helpers::*;
use crate::ids::FLOOD_THE_ENGINE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flood the Engine: Enchant creature or Vehicle
// When this Aura enters, tap enchanted permanent.
// Enchanted permanent loses all abilities and doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLOOD_THE_ENGINE,
        "Flood the Engine",
        "{2}{U}",
        creature_or_vehicle(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted permanent."),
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
