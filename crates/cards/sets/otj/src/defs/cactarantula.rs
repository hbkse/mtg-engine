use crate::helpers::*;
use crate::ids::CACTARANTULA;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cactarantula: This spell costs {1} less to cast if you control a Desert.
// Reach
// Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACTARANTULA,
        "Cactarantula",
        "{4}{G}{G}",
        &["Plant", "Spider"],
        6,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype("Desert")
                .you_control(),
        )),
    })
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
}
