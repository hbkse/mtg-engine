use crate::helpers::*;
use crate::ids::VOHAR_VODALIAN_DESECRATOR;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayTerms, PlayUntil};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Vohar, Vodalian Desecrator: {T}: Draw a card, then discard a card. If you discarded an instant or sorcery card this way, each opponent loses 1 life and you gain 1 life.
// {2}, Sacrifice Vohar: You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOHAR_VODALIAN_DESECRATOR,
        "Vohar, Vodalian Desecrator",
        "{U}{B}",
        &["Phyrexian", "Merfolk", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                draw_then_discard(1, 1),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::discarded(Who::You).object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                        ),
                        window: Window::ThisResolution,
                    },
                    drain(1),
                ),
            ]),
        )
        .with_text("{T}: Draw a card, then discard a card. If you discarded an instant or sorcery card this way, each opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::MayPlay {
                what: mtg_engine_core::effect::Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    exiled_instead_of_graveyard: true,
                    ..Default::default()
                },
            },
        )
        .with_text("{2}, Sacrifice Vohar: You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery."),
    )
}
