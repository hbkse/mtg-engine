use crate::ids::MINISTER_OF_INQUIRIES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Minister of Inquiries: When this creature enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}: Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINISTER_OF_INQUIRIES,
        "Minister of Inquiries",
        "{U}",
        &["Vedalken", "Advisor"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: 3.into(),
            },
        )
        .with_text("{T}, Pay {E}: Target player mills three cards."),
    )
}
