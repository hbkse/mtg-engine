use crate::helpers::*;
use crate::ids::SCHEMA_THIEF;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Schema Thief: Flying
// Whenever this creature deals combat damage to a player, create a token that's a copy of target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHEMA_THIEF,
        "Schema Thief",
        "{3}{U}",
        &["Vedalken", "Rogue", "Artificer"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .triggering_player_controls(),
            )],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
        .with_text("Whenever this creature deals combat damage to a player, create a token that's a copy of target artifact that player controls."),
    )
}
