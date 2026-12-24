use crate::ids::SLIPPERY_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Slippery Scoundrel: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// As long as you have the city's blessing, this creature has hexproof and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIPPERY_SCOUNDREL,
        "Slippery Scoundrel",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
