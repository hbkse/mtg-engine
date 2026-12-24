use crate::helpers::*;
use crate::ids::ANCIENT_ZIGGURAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::*;

// Ancient Ziggurat: {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::land(ANCIENT_ZIGGURAT, "Ancient Ziggurat").with_ability(tap_mana_ability(
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors().to_vec(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
