use crate::ids::FEAR_OF_BEING_HUNTED;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Fear of Being Hunted: Haste
// This creature must be blocked if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_BEING_HUNTED,
        "Fear of Being Hunted",
        "{1}{R}{R}",
        &["Nightmare"],
        4,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
}
