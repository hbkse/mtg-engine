use crate::helpers::*;
use crate::ids::GRATEFUL_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Grateful Apparition: Flying
// Whenever this creature deals combat damage to a player or planeswalker, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRATEFUL_APPARITION,
        "Grateful Apparition",
        "{1}{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
            vec![],
            Effect::Proliferate,
        )
        .with_text(
            "Whenever this creature deals combat damage to a player or planeswalker, proliferate.",
        ),
    )
}
