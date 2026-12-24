use crate::helpers::*;
use crate::ids::TREVA_THE_RENEWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Treva, the Renewer: Flying
// Whenever Treva deals combat damage to a player, you may pay {2}{W}. If you do, choose a color, then you gain 1 life for each permanent of that color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREVA_THE_RENEWER,
        "Treva, the Renewer",
        "{3}{G}{W}{U}",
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
                    mana: cost("{2}{W}"),
                    life: 0,
                },
                // Rule 608.2d: the color is chosen as it resolves.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: count(ObjectFilter::permanent().chosen_color()),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Treva deals combat damage to a player, you may pay {2}{W}. If you do, choose a color, then you gain 1 life for each permanent of that color."),
    )
}
