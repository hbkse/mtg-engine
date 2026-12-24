use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 red Wizard creature token with "{T}: Add {R}. Spend this mana
/// only to cast a planeswalker spell."
pub fn token() -> CardDefinition {
    creature("Wizard", &[Color::Red], &["Wizard"], 1, 1).with_ability(Ability::Activated(
        ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red]),
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().with_type(CardType::Planeswalker)),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        },
    ))
}
