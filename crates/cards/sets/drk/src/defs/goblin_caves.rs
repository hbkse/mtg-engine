use crate::ids::GOBLIN_CAVES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Caves: Enchant land
// As long as enchanted land is a basic Mountain, Goblin creatures get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GOBLIN_CAVES,
        "Goblin Caves",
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
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        },
    ))
}
