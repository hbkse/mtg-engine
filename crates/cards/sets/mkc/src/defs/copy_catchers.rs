use crate::helpers::*;
use crate::ids::COPY_CATCHERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Copy Catchers: Flying
// Whenever you surveil, you may pay {1}{U}. If you do, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COPY_CATCHERS, "Copy Catchers", "{1}{U}", &["Faerie"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::surveils(Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{U}"),
                        life: 0,
                    },
                    then: Some(Box::new(token_copy(Objects::This, Default::default()))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you surveil, you may pay {1}{U}. If you do, create a token that's a copy of this creature."),
        )
}
