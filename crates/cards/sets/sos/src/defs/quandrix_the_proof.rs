use crate::helpers::*;
use crate::ids::QUANDRIX_THE_PROOF;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Quandrix, the Proof: Flying, trample
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Instant and sorcery spells you cast from your hand have cascade.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUANDRIX_THE_PROOF,
        "Quandrix, the Proof",
        "{4}{G}{U}",
        &["Elder", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(Ability::cascade())
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: instant_or_sorcery_spell().cast_from_hand(),
        ability: Box::new(Ability::cascade()),
    }))
}
