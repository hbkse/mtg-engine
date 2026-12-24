use crate::ids::FACE_OF_DIVINITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Face of Divinity: Enchant creature
// Enchanted creature gets +2/+2.
// As long as another Aura is attached to enchanted creature, it has first strike and lifelink.
pub fn card() -> CardDefinition {
    // Rule 303.4: "enchanted creature" with another Aura on it as well.
    let twice_enchanted =
        || ObjectFilter::attached().has_attached(ObjectFilter::permanent().subtype("Aura").other());
    CardDefinition::aura(
        FACE_OF_DIVINITY,
        "Face of Divinity",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(twice_enchanted(), Keyword::FirstStrike))
    .with_ability(Ability::grant(twice_enchanted(), Keyword::Lifelink))
}
