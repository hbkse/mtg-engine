use crate::helpers::*;
use crate::ids::SCREECHING_SILCAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Screeching Silcaw: Flying
// Metalcraft — Whenever this creature deals combat damage to a player, if you control three or more artifacts, that player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_SILCAW,
        "Screeching Silcaw",
        "{1}{U}",
        &["Bird"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            metalcraft(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(4),
            },
        )
        .with_text("Metalcraft — Whenever this creature deals combat damage to a player, if you control three or more artifacts, that player mills four cards."),
    )
}
