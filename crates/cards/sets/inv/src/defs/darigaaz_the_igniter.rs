use crate::helpers::*;
use crate::ids::DARIGAAZ_THE_IGNITER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Darigaaz, the Igniter: Flying
// Whenever Darigaaz deals combat damage to a player, you may pay {2}{R}. If you do, choose a color, then that player reveals their hand and Darigaaz deals damage to the player equal to the number of cards of that color revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARIGAAZ_THE_IGNITER, "Darigaaz, the Igniter", "{3}{B}{R}{G}", &["Dragon"], 6, 6)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                // Rule 608.2d: the color is chosen as this resolves.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer))),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Triggering),
                        amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer).chosen_color()),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Darigaaz deals combat damage to a player, you may pay {2}{R}. If you do, choose a color, then that player reveals their hand and Darigaaz deals damage to the player equal to the number of cards of that color revealed this way."),
    )
}
