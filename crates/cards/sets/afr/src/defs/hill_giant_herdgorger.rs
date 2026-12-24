use crate::ids::HILL_GIANT_HERDGORGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hill Giant Herdgorger: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HILL_GIANT_HERDGORGER,
        "Hill Giant Herdgorger",
        "{4}{G}{G}",
        &["Giant"],
        7,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
