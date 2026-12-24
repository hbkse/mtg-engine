use crate::helpers::*;
use crate::ids::BEASTCALLER_SAVANT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Beastcaller Savant: Haste
// {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEASTCALLER_SAVANT,
        "Beastcaller Savant",
        "{1}{G}",
        &["Elf", "Shaman", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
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
            },
        )
    }))
}
