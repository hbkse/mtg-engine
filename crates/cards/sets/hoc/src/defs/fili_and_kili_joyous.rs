use crate::helpers::*;
use crate::ids::FILI_AND_KILI_JOYOUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Fíli and Kíli, Joyous: Haste
// {T}: Add {R}{R}. Spend this mana only to cast Dwarf, Equipment, and Saga spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILI_AND_KILI_JOYOUS,
        "Fíli and Kíli, Joyous",
        "{2}{R}",
        &["Dwarf", "Bard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Red; 2]),
        restriction: Some(ManaRestriction {
            spells: Some(
                ObjectFilter::spell()
                    .subtype("Dwarf")
                    .subtype("Equipment")
                    .subtype("Saga"),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
