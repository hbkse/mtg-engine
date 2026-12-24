use crate::ids::APEX_WITCHSTALKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Apex Witchstalker: Menace (This creature can't be blocked except by two or more creatures.) When this creature enters or dies, you gain 2 life. Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APEX_WITCHSTALKER,
        "Apex Witchstalker",
        "{4}{B}{B}",
        &["Wolf"],
        6,
        4,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters or dies, you gain 2 life."),
    )
    .with_ability(
        Ability::when_dies(Effect::gain_life(2))
            .with_text("When this creature enters or dies, you gain 2 life."),
    )
    // Rule 702.29e.
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
