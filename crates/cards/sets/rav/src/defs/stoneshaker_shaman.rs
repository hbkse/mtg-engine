use crate::ids::STONESHAKER_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Stoneshaker Shaman: At the beginning of each player's end step, that player sacrifices an untapped land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONESHAKER_SHAMAN,
        "Stoneshaker Shaman",
        "{2}{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .tapped(false),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's end step, that player sacrifices an untapped land of their choice."),
    )
}
