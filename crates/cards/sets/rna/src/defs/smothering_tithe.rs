use crate::helpers::*;
use crate::ids::SMOTHERING_TITHE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Smothering Tithe: Whenever an opponent draws a card, that player may pay {2}. If the player doesn't, you create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SMOTHERING_TITHE, "Smothering Tithe", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::create_tokens(
                    token("rna", token_ids::TREASURE),
                    1,
                ))),
            },
        )
        .with_text("Whenever an opponent draws a card, that player may pay {2}. If the player doesn't, you create a Treasure token."),
    )
}
