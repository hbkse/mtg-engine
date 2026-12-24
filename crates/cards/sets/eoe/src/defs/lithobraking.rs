use crate::helpers::*;
use crate::ids::LITHOBRAKING;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Lithobraking: Create a Lander token. Then you may sacrifice an artifact. When you do, Lithobraking deals 2 damage to each creature. (A Lander token is an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(LITHOBRAKING, "Lithobraking", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                },
                // Rule 603.12: a reflexive triggered ability.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Fixed(2),
                    }),
                })),
                otherwise: None,
            },
        ]),
    )
}
