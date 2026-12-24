use crate::ids::RESERVOIR_WALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reservoir Walker: When this creature enters, you gain 3 life and get {E}{E}{E} (three energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESERVOIR_WALKER,
        "Reservoir Walker",
        "{5}",
        &["Construct"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_life(3),
            Effect::energy(PlayerRef::Controller, 3),
        ]))
        .with_text(
            "When this creature enters, you gain 3 life and get {E}{E}{E} (three energy counters).",
        ),
    )
}
