use crate::ids::STEAM_FRIGATE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Steam Frigate: This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEAM_FRIGATE,
        "Steam Frigate",
        "{2}{U}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
