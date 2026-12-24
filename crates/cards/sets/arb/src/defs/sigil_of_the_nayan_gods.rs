use crate::helpers::*;
use crate::ids::SIGIL_OF_THE_NAYAN_GODS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sigil of the Nayan Gods: Enchant creature
// Enchanted creature gets +1/+1 for each creature you control.
// Cycling {G/W} ({G/W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    let each = || count(creatures_you_control());
    CardDefinition::enchantment(
        SIGIL_OF_THE_NAYAN_GODS,
        "Sigil of the Nayan Gods",
        "{1}{G}{W}",
    )
    .with_subtypes(&["Aura"])
    .with_ability(Ability::Enchant(ObjectFilter::creature()))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: each(),
        toughness: each(),
    }))
    .with_ability(Ability::cycling("{G/W}"))
}
