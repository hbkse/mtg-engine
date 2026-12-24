use crate::ids::KARAKYK_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Karakyk Guardian: Flying, vigilance, trample
// This creature has hexproof as long as it hasn't dealt damage yet. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARAKYK_GUARDIAN,
        "Karakyk Guardian",
        "{3}{G}{U}{R}",
        &["Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample])
    // Rule 120.1: any damage it has dealt since it entered.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().dealt_damage(false),
        ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
    }))
}
