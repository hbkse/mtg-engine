use crate::ids::PALLADIA_MORS_THE_RUINER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Palladia-Mors, the Ruiner: Flying, vigilance, trample
// Palladia-Mors has hexproof as long as it hasn't dealt damage yet.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALLADIA_MORS_THE_RUINER,
        "Palladia-Mors, the Ruiner",
        "{3}{R}{G}{W}",
        &["Elder", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample])
    // Rule 120.1: any damage it has dealt since it entered.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().dealt_damage(false),
        ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
    }))
}
