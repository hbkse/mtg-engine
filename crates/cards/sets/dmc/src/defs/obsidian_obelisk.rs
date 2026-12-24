use crate::helpers::*;
use crate::ids::OBSIDIAN_OBELISK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Obsidian Obelisk: This artifact enters tapped.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBSIDIAN_OBELISK, "Obsidian Obelisk", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().multicolored()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
