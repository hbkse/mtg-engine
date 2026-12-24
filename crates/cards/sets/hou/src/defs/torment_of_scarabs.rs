use crate::helpers::*;
use crate::ids::TORMENT_OF_SCARABS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Torment of Scarabs: Enchant player
// At the beginning of enchanted player's upkeep, that player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        TORMENT_OF_SCARABS,
        "Torment of Scarabs",
        "{3}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::EnchantedPlayer,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::EnchantedPlayer))),
            },
        )
        .with_text("At the beginning of enchanted player's upkeep, that player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card."),
    )
}
