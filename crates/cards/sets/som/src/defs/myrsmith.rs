use crate::helpers::*;
use crate::ids::MYRSMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Myrsmith: Whenever you cast an artifact spell, you may pay {1}. If you do, create a 1/1 colorless Myr artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYRSMITH, "Myrsmith", "{1}{W}", &["Human", "Artificer"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("som", token_ids::MYR_1_1_COLORLESS),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast an artifact spell, you may pay {1}. If you do, create a 1/1 colorless Myr artifact creature token."),
        )
}
