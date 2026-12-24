use crate::helpers::*;
use crate::ids::SADISTIC_SKYMARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sadistic Skymarcher: As an additional cost to cast this spell, reveal a Vampire card from your hand or pay {1}.
// Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SADISTIC_SKYMARCHER,
        "Sadistic Skymarcher",
        "{2}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Vampire")),
        mana("{1}"),
    ])))
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
