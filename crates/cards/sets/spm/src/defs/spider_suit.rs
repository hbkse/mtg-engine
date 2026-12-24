use crate::helpers::*;
use crate::ids::SPIDER_SUIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Spider-Suit: Equipped creature gets +2/+2 and is a Spider Hero in addition to its other types.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SPIDER_SUIT, "Spider-Suit", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        // Rule 205.1b: "in addition to its other types".
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Spider", "Hero"]),
            ..Default::default()
        }))
}
