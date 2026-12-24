use crate::helpers::*;
use crate::ids::WINDWRIGHT_MAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Windwright Mage: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// This creature has flying as long as an artifact card is in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDWRIGHT_MAGE,
        "Windwright Mage",
        "{W}{U}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_own(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
