use crate::helpers::*;
use crate::ids::BELLOWING_MAULER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Bellowing Mauler: At the beginning of your end step, each player loses 4 life unless they sacrifice a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_MAULER,
        "Bellowing Mauler",
        "{4}{B}",
        &["Ogre", "Warrior"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rules 101.4 / 118.12: each player in turn order.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().token(false),
                    },
                    then: None,
                    otherwise: Some(Box::new(lose(4, PlayerRef::ThatPlayer))),
                }),
            },
        )
        .with_text("At the beginning of your end step, each player loses 4 life unless they sacrifice a nontoken creature of their choice."),
    )
}
