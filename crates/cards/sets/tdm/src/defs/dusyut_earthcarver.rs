use crate::ids::DUSYUT_EARTHCARVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Dusyut Earthcarver: Reach
// When this creature enters, it endures 3. (Put three +1/+1 counters on it or create a 3/3 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSYUT_EARTHCARVER,
        "Dusyut Earthcarver",
        "{5}{G}",
        &["Elephant", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_enters(Effect::endure(Objects::This, Amount::Fixed(3)))
            .with_text("When this creature enters, it endures 3."),
    )
}
