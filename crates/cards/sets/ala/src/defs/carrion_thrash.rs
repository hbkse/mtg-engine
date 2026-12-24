use crate::helpers::*;
use crate::ids::CARRION_THRASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Carrion Thrash: When this creature dies, you may pay {2}. If you do, return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRION_THRASH,
        "Carrion Thrash",
        "{2}{B}{R}{G}",
        &["Lizard", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::dies(
                mtg_engine_core::target::ObjectFilter::attached_self(),
            ),
            vec![TargetSpec::object(creature_card_in_your_graveyard().other())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("When this creature dies, you may pay {2}. If you do, return another target creature card from your graveyard to your hand."),
    )
}
