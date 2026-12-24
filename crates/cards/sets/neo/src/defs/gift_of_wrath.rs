use crate::helpers::*;
use crate::ids::GIFT_OF_WRATH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gift of Wrath: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets +2/+2 and has menace. (It can't be blocked except by two or more creatures.)
// When this Aura leaves the battlefield, create a 2/2 red Spirit creature token with menace.
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        GIFT_OF_WRATH,
        "Gift of Wrath",
        "{3}{R}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("neo", token_ids::SPIRIT_2_2_RED), 1),
        )
        .with_text("When this Aura leaves the battlefield, create a 2/2 red Spirit creature token with menace."),
    )
}
