use crate::helpers::*;
use crate::ids::MOKU_MEANDERING_DRUMMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Moku, Meandering Drummer: Whenever you cast a noncreature spell, you may pay {1}. If you do, Moku gets +2/+1 and creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOKU_MEANDERING_DRUMMER,
        "Moku, Meandering Drummer",
        "{1}{R}",
        &["Human", "Bard", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::pump_self(2, 1),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Haste,
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {1}. If you do, Moku gets +2/+1 and creatures you control gain haste until end of turn."),
    )
}
