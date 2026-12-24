use crate::helpers::*;
use crate::ids::SAHEELI_RAI;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Saheeli Rai: +1: Scry 1. Saheeli Rai deals 1 damage to each opponent.
// −2: Create a token that's a copy of target artifact or creature you control, except it's an artifact in addition to its other types. That token gains haste. Exile it at the beginning of the next end step.
// −7: Search your library for up to three artifact cards with different names, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SAHEELI_RAI, "Saheeli Rai", "{1}{U}{R}", "Saheeli", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![Effect::scry(1), each_opponent_damage(1)]),
            )
            .with_text("+1: Scry 1. Saheeli Rai deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(artifact_or_creature().you_control())],
                Effect::seq(vec![
                    token_copy(
                        Objects::Target(0),
                        CopyExceptions {
                            add_types: vec![CardType::Artifact],
                            ..Default::default()
                        },
                    ).named("created"),
                    // "That token gains haste": an effect on it with no
                    // duration (it isn't part of its copiable values).
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Haste))),
                        until_end_of_turn: false,
                    },
                    // Rule 603.7c: the token, fixed when the delayed trigger
                    // is created.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("−2: Create a token that's a copy of target artifact or creature you control, except it's an artifact in addition to its other types. That token gains haste. Exile it at the beginning of the next end step."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    max: Amount::Fixed(3),
                    together: vec![Together::DifferentNames],
                    destination: CardDestination::Battlefield,
                },
            )
            .with_text("−7: Search your library for up to three artifact cards with different names, put them onto the battlefield, then shuffle."),
        )
}
