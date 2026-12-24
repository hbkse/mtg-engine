use crate::helpers::*;
use crate::ids::HUMBLE_NATURALIST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::*;

// Humble Naturalist: {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUMBLE_NATURALIST,
        "Humble Naturalist",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        3,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
