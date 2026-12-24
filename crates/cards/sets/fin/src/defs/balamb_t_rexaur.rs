use crate::ids::BALAMB_T_REXAUR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Balamb T-Rexaur: Trample
// When this creature enters, you gain 3 life.
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALAMB_T_REXAUR,
        "Balamb T-Rexaur",
        "{4}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
