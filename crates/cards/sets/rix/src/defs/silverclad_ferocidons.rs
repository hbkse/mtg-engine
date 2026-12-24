use crate::ids::SILVERCLAD_FEROCIDONS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Silverclad Ferocidons: Enrage — Whenever this creature is dealt damage, each opponent sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERCLAD_FEROCIDONS,
        "Silverclad Ferocidons",
        "{5}{R}{R}",
        &["Dinosaur"],
        8,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Enrage — Whenever this creature is dealt damage, each opponent sacrifices a permanent of their choice."),
    )
}
