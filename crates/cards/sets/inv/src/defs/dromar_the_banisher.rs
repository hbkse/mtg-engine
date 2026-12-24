use crate::helpers::*;
use crate::ids::DROMAR_THE_BANISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Dromar, the Banisher: Flying
// Whenever Dromar deals combat damage to a player, you may pay {2}{U}. If you do, choose a color, then return all creatures of that color to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROMAR_THE_BANISHER, "Dromar, the Banisher", "{3}{W}{U}{B}", &["Dragon"], 6, 6)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{U}"),
                    life: 0,
                },
                // Rule 608.2d: the color is chosen as this resolves.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::creature().chosen_color(),
                    )),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Dromar deals combat damage to a player, you may pay {2}{U}. If you do, choose a color, then return all creatures of that color to their owners' hands."),
    )
}
