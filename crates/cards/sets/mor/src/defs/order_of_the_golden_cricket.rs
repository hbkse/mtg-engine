use crate::helpers::*;
use crate::ids::ORDER_OF_THE_GOLDEN_CRICKET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Order of the Golden Cricket: Whenever this creature attacks, you may pay {W}. If you do, it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_THE_GOLDEN_CRICKET,
        "Order of the Golden Cricket",
        "{1}{W}",
        &["Kithkin", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_keyword(
                    Objects::This,
                    Keyword::Flying,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {W}. If you do, it gains flying until end of turn."),
    )
}
