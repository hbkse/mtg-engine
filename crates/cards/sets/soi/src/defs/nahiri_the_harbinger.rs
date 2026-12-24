use crate::helpers::*;
use crate::ids::NAHIRI_THE_HARBINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Nahiri, the Harbinger: +2: You may discard a card. If you do, draw a card.
// −2: Exile target enchantment, tapped artifact, or tapped creature.
// −8: Search your library for an artifact or creature card, put it onto the battlefield, then shuffle. It gains haste. Return it to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NAHIRI_THE_HARBINGER,
        "Nahiri, the Harbinger",
        "{2}{R}{W}",
        "Nahiri",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    discard(1),
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::discarded(Who::You),
                            window: Window::ThisResolution,
                        },
                        Effect::draw(1),
                    ),
                ])),
            },
        )
        .with_text("+2: You may discard a card. If you do, draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                ObjectFilter::permanent()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .tapped(true),
                ObjectFilter::creature().tapped(true),
            ]))],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−2: Exile target enchantment, tapped artifact, or tapped creature."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature),
                    1,
                    CardDestination::Battlefield,
                ).named("found"),
                // Rule 611.2a: no stated duration.
                gains_keyword_indefinitely(Objects::named("found"), Keyword::Haste),
                // Rule 603.7c: the found card, fixed as the delayed trigger is created.
                at_next_end_step(Effect::ReturnToHand(Objects::named("found"))),
            ]),
        )
        .with_text("−8: Search your library for an artifact or creature card, put it onto the battlefield, then shuffle. It gains haste. Return it to your hand at the beginning of the next end step."),
    )
}
