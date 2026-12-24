use crate::helpers::*;
use crate::ids::AERIAL_MODIFICATION;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Aerial Modification: Enchant creature or Vehicle
// As long as enchanted permanent is a Vehicle, it's a creature in addition to its other types.
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AERIAL_MODIFICATION,
        "Aerial Modification",
        "{4}{W}",
        creature_or_vehicle(),
    )
    // Rule 205.1b: a Vehicle is also a creature (layer 4), so the next
    // line's bonus applies to it.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached().subtype("Vehicle"),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            ..Default::default()
        },
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
