use crate::helpers::*;
use crate::ids::PRISMARI_THE_INSPIRATION;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Prismari, the Inspiration: Flying
// Ward—Pay 5 life.
// Instant and sorcery spells you cast have storm. (Whenever you cast an instant or sorcery spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRISMARI_THE_INSPIRATION,
        "Prismari, the Inspiration",
        "{5}{U}{R}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("", 5))
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: instant_or_sorcery_spell(),
        ability: Box::new(Ability::storm()),
    }))
}
