use crate::helpers::*;
use crate::ids::WITHERBLOOM_THE_BALANCER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Witherbloom, the Balancer: Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
// Flying, deathtouch
// Instant and sorcery spells you cast have affinity for creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITHERBLOOM_THE_BALANCER,
        "Witherbloom, the Balancer",
        "{6}{B}{G}",
        &["Elder", "Dragon"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Affinity(creatures_you_control()))
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: instant_or_sorcery_spell(),
        ability: Box::new(Ability::Affinity(creatures_you_control())),
    }))
}
