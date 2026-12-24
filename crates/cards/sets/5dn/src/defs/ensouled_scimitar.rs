use crate::helpers::*;
use crate::ids::ENSOULED_SCIMITAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ensouled Scimitar: {3}: This artifact becomes a 1/5 Spirit artifact creature with flying until end of turn. (Equipment that's a creature can't equip a creature.)
// Equipped creature gets +1/+5.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENSOULED_SCIMITAR, "Ensouled Scimitar", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::activated(vec![mana("{3}")], vec![], animates("Spirit", 1, 5, &[Keyword::Flying])).with_text("{3}: This artifact becomes a 1/5 Spirit artifact creature with flying until end of turn. (Equipment that's a creature can't equip a creature.)"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 1, 5))
}
