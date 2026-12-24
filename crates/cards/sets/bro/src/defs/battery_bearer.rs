use crate::helpers::*;
use crate::ids::BATTERY_BEARER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Battery Bearer: Creatures you control have "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell."
// Whenever you cast an artifact spell with mana value 6 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTERY_BEARER,
        "Battery Bearer",
        "{2}{G}{U}",
        &["Human", "Artificer"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                    restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
                    rider: None,
                    persistent: false,
                },
            )
        })),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Artifact)
                    .min_mana_value(6),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever you cast an artifact spell with mana value 6 or greater, draw a card.",
        ),
    )
}
