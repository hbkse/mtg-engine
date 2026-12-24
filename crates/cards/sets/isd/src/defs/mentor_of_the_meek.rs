use crate::helpers::*;
use crate::ids::MENTOR_OF_THE_MEEK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Mentor of the Meek: Whenever another creature you control with power 2 or less enters, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENTOR_OF_THE_MEEK,
        "Mentor of the Meek",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::enters(creatures_you_control().other().max_power(2)),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}"),
                life: 0,
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        },
    ).with_text("Whenever another creature you control with power 2 or less enters, you may pay {1}. If you do, draw a card."))
}
