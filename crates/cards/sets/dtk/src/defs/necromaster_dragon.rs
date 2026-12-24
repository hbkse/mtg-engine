use crate::helpers::*;
use crate::ids::NECROMASTER_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use crate::token_ids;

// Necromaster Dragon: Flying
// Whenever this creature deals combat damage to a player, you may pay {2}. If you do, create a 2/2 black Zombie creature token and each opponent mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROMASTER_DRAGON, "Necromaster Dragon", "{3}{U}{B}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{2}"), life: 0 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("dtk", token_ids::ZOMBIE_2_2_BLACK), 1),
                    Effect::Mill { player: PlayerRef::EachOpponent, count: Amount::Fixed(2) },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may pay {2}. If you do, create a 2/2 black Zombie creature token and each opponent mills two cards."),
    )
}
