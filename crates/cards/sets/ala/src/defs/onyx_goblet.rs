use crate::ids::ONYX_GOBLET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Onyx Goblet: {T}: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ONYX_GOBLET, "Onyx Goblet", "{2}{B}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Target player loses 1 life."),
    )
}
