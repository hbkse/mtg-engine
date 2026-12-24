use crate::helpers::*;
use crate::ids::MIND_MEANDERER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Meanderer: Flying This creature has vigilance as long as you control a Jace planeswalker. When this creature enters, it fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIND_MEANDERER,
        "Mind Meanderer",
        "{3}{G}{U}{U}",
        &["Bird", "Fish", "Illusion"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Jace")
                    .you_control(),
            ),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Vigilance)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls().optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text(
            "When this creature enters, it fights up to one target creature an opponent controls.",
        ),
    )
}
