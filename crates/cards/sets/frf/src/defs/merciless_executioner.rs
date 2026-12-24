use crate::ids::MERCILESS_EXECUTIONER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Merciless Executioner: When this creature enters, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCILESS_EXECUTIONER,
        "Merciless Executioner",
        "{2}{B}",
        &["Orc", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, each player sacrifices a creature of their choice."),
    )
}
