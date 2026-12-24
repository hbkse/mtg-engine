use crate::ids::CATHARTIC_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Cathartic Adept: {T}: Target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATHARTIC_ADEPT,
        "Cathartic Adept",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Target player mills a card."),
    )
}
