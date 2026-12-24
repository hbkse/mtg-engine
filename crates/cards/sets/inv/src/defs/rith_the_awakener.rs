use crate::helpers::*;
use crate::ids::RITH_THE_AWAKENER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rith, the Awakener: Flying
// Whenever Rith deals combat damage to a player, you may pay {2}{G}. If you do, choose a color, then create a 1/1 green Saproling creature token for each permanent of that color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RITH_THE_AWAKENER,
        "Rith, the Awakener",
        "{3}{R}{G}{W}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("tsb", token_ids::SAPROLING),
                        count(ObjectFilter::permanent().chosen_color()),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Rith deals combat damage to a player, you may pay {2}{G}. If you do, choose a color, then create a 1/1 green Saproling creature token for each permanent of that color."),
    )
}
