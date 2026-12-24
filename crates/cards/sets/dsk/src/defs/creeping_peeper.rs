use crate::ids::CREEPING_PEEPER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType, SpecialActionKind};
use mtg_engine_core::target::ObjectFilter;

// Creeping Peeper: {T}: Add {U}. Spend this mana only to cast an enchantment spell, unlock a door, or turn a permanent face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CREEPING_PEEPER, "Creeping Peeper", "{1}{U}", &["Eye"], 2, 1)
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                    // Rules 106.6 / 116.2b / 116.2m.
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().with_type(Enchantment)),
                        special_actions: vec![
                            SpecialActionKind::UnlockDoor,
                            SpecialActionKind::TurnFaceUp,
                        ],
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
}
