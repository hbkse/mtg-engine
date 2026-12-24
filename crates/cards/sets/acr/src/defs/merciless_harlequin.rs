use crate::helpers::*;
use crate::ids::MERCILESS_HARLEQUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Merciless Harlequin: Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// When this creature enters, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCILESS_HARLEQUIN,
        "Merciless Harlequin",
        "{2}{B}",
        &["Human", "Assassin"],
        2,
        1,
    )
    .with_ability(Ability::freerunning("{1}{B}"))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
}
