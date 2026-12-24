use crate::helpers::*;
use crate::ids::WILD_LEOTAU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Wild Leotau: At the beginning of your upkeep, sacrifice this creature unless you pay {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_LEOTAU, "Wild Leotau", "{2}{G}{G}", &["Cat"], 5, 4).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Sacrifice {
                    what: Objects::This,
                    player: None,
                })),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {G}."),
    )
}
