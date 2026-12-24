use crate::ids::HAMMERHEAD_SHARK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hammerhead Shark: This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMERHEAD_SHARK,
        "Hammerhead Shark",
        "{1}{U}",
        &["Shark"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
