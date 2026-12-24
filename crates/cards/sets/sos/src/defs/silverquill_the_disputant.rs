use crate::helpers::*;
use crate::ids::SILVERQUILL_THE_DISPUTANT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Silverquill, the Disputant: Flying, vigilance
// Each instant and sorcery spell you cast has casualty 1. (As you cast that spell, you may sacrifice a creature with power 1 or greater. When you do, copy the spell and you may choose new targets for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERQUILL_THE_DISPUTANT,
        "Silverquill, the Disputant",
        "{2}{W}{B}",
        &["Elder", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: instant_or_sorcery_spell(),
        ability: Box::new(Ability::casualty(1)),
    }))
}
