use crate::ids::GOBLIN_SHRINE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Shrine: Enchant land
// As long as enchanted land is a basic Mountain, Goblin creatures get +1/+0.
// When this Aura leaves the battlefield, it deals 1 damage to each Goblin creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GOBLIN_SHRINE,
        "Goblin Shrine",
        "{1}{R}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic)
                .subtype("Mountain"),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().subtype("Goblin"),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::damage(
                1,
                DamageTo::Each(ObjectFilter::creature().subtype("Goblin")),
            ),
        )
        .with_text(
            "When this Aura leaves the battlefield, it deals 1 damage to each Goblin creature.",
        ),
    )
}
