use crate::helpers::*;
use crate::ids::HASRAN_OGRESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Hasran Ogress: Whenever this creature attacks, it deals 3 damage to you unless you pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HASRAN_OGRESS, "Hasran Ogress", "{B}{B}", &["Ogre"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::damage(3, PlayerRef::Controller))),
                },
            )
            .with_text(
                "Whenever this creature attacks, it deals 3 damage to you unless you pay {2}.",
            ),
        )
}
