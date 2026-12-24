use crate::helpers::*;
use crate::ids::CROSIS_THE_PURGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Crosis, the Purger: Flying
// Whenever Crosis deals combat damage to a player, you may pay {2}{B}. If you do, choose a color, then that player reveals their hand and discards all cards of that color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CROSIS_THE_PURGER, "Crosis, the Purger", "{3}{U}{B}{R}", &["Dragon"], 6, 6)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                // Rule 608.2d: the color is chosen as this resolves.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer))),
                    Effect::DiscardObjects(Objects::Matching(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer).chosen_color(),
                    )),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Crosis deals combat damage to a player, you may pay {2}{B}. If you do, choose a color, then that player reveals their hand and discards all cards of that color."),
    )
}
