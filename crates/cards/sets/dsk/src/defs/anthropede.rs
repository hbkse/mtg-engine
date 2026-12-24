use crate::ids::ANTHROPEDE;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anthropede: Reach
// When this creature enters, you may discard a card or pay {2}. When you do, destroy target Room.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANTHROPEDE, "Anthropede", "{3}{G}", &["Insect"], 3, 4)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::OneOf(vec![
                    ResolutionCost::Discard { count: 1 },
                    ResolutionCost::ManaAmount {
                        amount: Amount::Fixed(2),
                    },
                ]),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::permanent().subtype("Room"))],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            })
            .with_text("When this creature enters, you may discard a card or pay {2}. When you do, destroy target Room."),
        )
}
