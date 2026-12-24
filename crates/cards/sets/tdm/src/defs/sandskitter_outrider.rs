use crate::ids::SANDSKITTER_OUTRIDER;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Sandskitter Outrider: Menace
// When this creature enters, it endures 2. (Put two +1/+1 counters on it or create a 2/2 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSKITTER_OUTRIDER,
        "Sandskitter Outrider",
        "{3}{B}",
        &["Goblin", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_enters(Effect::endure(Objects::This, Amount::Fixed(2)))
            .with_text("When this creature enters, it endures 2."),
    )
}
