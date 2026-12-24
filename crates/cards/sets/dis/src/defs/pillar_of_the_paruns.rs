use crate::helpers::*;
use crate::ids::PILLAR_OF_THE_PARUNS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Pillar of the Paruns: {T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.
pub fn card() -> CardDefinition {
    CardDefinition::land(PILLAR_OF_THE_PARUNS, "Pillar of the Paruns").with_ability(
        tap_mana_ability(Effect::ProduceMana {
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
        }),
    )
}
