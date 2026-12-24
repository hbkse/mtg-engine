use crate::ids::DEEP_SEA_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Deep-Sea Serpent: This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_SEA_SERPENT,
        "Deep-Sea Serpent",
        "{4}{U}{U}",
        &["Serpent"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
