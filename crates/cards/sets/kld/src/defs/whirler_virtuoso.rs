use crate::helpers::*;
use crate::ids::WHIRLER_VIRTUOSO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Whirler Virtuoso: When this creature enters, you get {E}{E}{E} (three energy counters).
// Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIRLER_VIRTUOSO,
        "Whirler Virtuoso",
        "{1}{U}{R}",
        &["Vedalken", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
            .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(3)],
            vec![],
            Effect::create_tokens(token("kld", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text(
            "Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    )
}
