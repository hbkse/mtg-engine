use crate::helpers::*;
use crate::ids::ESPERS_TO_MAGICITE;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Espers to Magicite: Exile each opponent's graveyard. When you do, choose up to one target creature card exiled this way. Create a token that's a copy of that card, except it's an artifact and it loses all other card types.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESPERS_TO_MAGICITE, "Espers to Magicite", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().opponent_controls(),
            ))
            .named("exiled"),
            // Rule 603.12: "When you do"; an empty graveyard exiles nothing.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("exiled"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(
                            ObjectFilter::card_in_exile()
                                .with_type(CardType::Creature)
                                .among(Objects::named("exiled")),
                        )
                        .optional(),
                    ],
                    // Rules 707.9b / 205.1a: an artifact and nothing else,
                    // without the subtypes of the types it loses.
                    effect: Box::new(token_copy(
                        Objects::Target(0),
                        CopyExceptions {
                            set_types: Some(vec![CardType::Artifact]),
                            ..Default::default()
                        },
                    )),
                },
            ),
        ]),
    )
}
