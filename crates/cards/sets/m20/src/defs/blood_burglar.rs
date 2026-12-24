use crate::ids::BLOOD_BURGLAR;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Blood Burglar: During your turn, this creature has lifelink.(Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_BURGLAR,
        "Blood Burglar",
        "{1}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
}
