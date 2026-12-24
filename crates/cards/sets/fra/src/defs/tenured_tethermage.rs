use crate::helpers::*;
use crate::ids::TENURED_TETHERMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Tenured Tethermage: When this creature enters, you may sacrifice a land. If you do, create two tapped Heartwood tokens. (They're red and green artifacts with "{T}: Add {R} or {G}.") Tap two untapped artifacts you control: Put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENURED_TETHERMAGE,
        "Tenured Tethermage",
        "{1}{R}{G}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().with_type(CardType::Land).you_control(),
            },
            then: Some(Box::new(Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fra", token_ids::HEARTWOOD)),
                count: Amount::Fixed(2),
                tapped: true,
                counters: vec![],
                attached_to: None,
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice a land. If you do, create two tapped Heartwood tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(), 2)],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Tap two untapped artifacts you control: Put two +1/+1 counters on this creature."),
    )
}
