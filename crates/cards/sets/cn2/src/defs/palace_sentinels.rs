use crate::ids::PALACE_SENTINELS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Palace Sentinels: When this creature enters, you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALACE_SENTINELS,
        "Palace Sentinels",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
}
