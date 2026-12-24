use crate::helpers::*;
use crate::ids::SABER_ANTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Saber Ants: Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SABER_ANTS, "Saber Ants", "{3}{G}", &["Insect"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("mmq", token_ids::INSECT_1_1_GREEN)),
                        count: Amount::EventAmount,
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    }),
                },
            )
            .with_text("Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens."),
        )
}
