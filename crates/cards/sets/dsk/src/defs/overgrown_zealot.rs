use crate::helpers::*;
use crate::ids::OVERGROWN_ZEALOT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, SpecialActionKind};

// Overgrown Zealot: {T}: Add one mana of any color.
// {T}: Add two mana of any one color. Spend this mana only to turn permanents face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERGROWN_ZEALOT,
        "Overgrown Zealot",
        "{1}{G}",
        &["Elf", "Druid"],
        0,
        4,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 2,
                },
                // Rules 106.6 / 116.2b.
                restriction: Some(ManaRestriction {
                    special_actions: vec![SpecialActionKind::TurnFaceUp],
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    }))
}
