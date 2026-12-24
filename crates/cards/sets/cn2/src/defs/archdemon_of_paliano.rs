use crate::helpers::*;
use crate::ids::ARCHDEMON_OF_PALIANO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Archdemon of Paliano: Draft this card face up.
// As long as this card is face up during the draft, you can't look at booster packs and must draft cards at random. After you draft three cards this way, turn this card face down. (You may look at cards as you draft them.)
// Flying
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Draft this card face up. As long as this card is face up
    // during the draft, you can't look at booster packs ..." never applied.
    CardDefinition::creature(
        ARCHDEMON_OF_PALIANO,
        "Archdemon of Paliano",
        "{2}{B}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_ability(refers_to_the_draft())
    .with_keywords(&[Keyword::Flying])
}
