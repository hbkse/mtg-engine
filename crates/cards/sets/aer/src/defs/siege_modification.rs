use crate::helpers::*;
use crate::ids::SIEGE_MODIFICATION;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Siege Modification: Enchant creature or Vehicle
// As long as enchanted permanent is a Vehicle, it's a creature in addition to its other types.
// Enchanted creature gets +3/+0 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SIEGE_MODIFICATION,
        "Siege Modification",
        "{1}{R}{R}",
        creature_or_vehicle(),
    )
    // Rule 205.1b: a Vehicle is also a creature (layer 4), so the next
    // lines' bonuses apply to it.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached().subtype("Vehicle"),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            ..Default::default()
        },
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
