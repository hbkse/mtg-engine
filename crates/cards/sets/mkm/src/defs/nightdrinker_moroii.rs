use crate::ids::NIGHTDRINKER_MOROII;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Nightdrinker Moroii: Flying
// When this creature enters, you lose 3 life.
// Disguise {B}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTDRINKER_MOROII,
        "Nightdrinker Moroii",
        "{3}{B}",
        &["Vampire"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(3),
        })
        .with_text("When this creature enters, you lose 3 life."),
    )
    .with_ability(Ability::disguise("{B}{B}"))
}
