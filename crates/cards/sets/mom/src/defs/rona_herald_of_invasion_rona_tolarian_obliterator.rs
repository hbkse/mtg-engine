use crate::helpers::*;
use crate::ids::RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Rona, Herald of Invasion: Whenever you cast a legendary spell, untap Rona.
// {T}: Draw a card, then discard a card.
// {5}{B/P}: Transform Rona. Activate only as a sorcery. ({B/P} can be paid with either {B} or 2 life.)
// // Rona, Tolarian Obliterator: Trample
// Whenever a source deals damage to Rona, that source's controller exiles a card from their hand at random. If it's a land card, you may put it onto the battlefield under your control. Otherwise, you may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    // The controller of the source that dealt Rona the damage.
    let their_hand = || {
        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ControllerOf(That::TriggeringOther))
    };
    CardDefinition::creature(
        RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR,
        "Rona, Herald of Invasion",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().supertype(mtg_engine_core::card::Supertype::Legendary),
            ),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a legendary spell, untap Rona."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], draw_then_discard(1, 1))
            .with_text("{T}: Draw a card, then discard a card."),
    )
    .with_ability(transform_ability(
        "{5}{B/P}",
        "{5}{B/P}: Transform Rona. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR,
            "Rona, Tolarian Obliterator",
            "",
            &["Phyrexian", "Wizard"],
            5,
            5,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Blue])
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for each source dealing damage to it.
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(their_hand()),
                        filter: their_hand(),
                        count: 1,
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::if_else(
                        mtg_engine_core::effect::Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::card_in_exile().with_type(CardType::Land),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: false,
                                tapped: false,
                                counters: vec![],
                                under: Some(PlayerRef::Controller),
                                attached_to: None,
                            }),
                        },
                        Effect::CastIfAble {
less: 0,
                            what: Objects::named("exiled"),
                            player: PlayerRef::Controller,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        },
                    ),
                ]),
            )
            .with_text("Whenever a source deals damage to Rona, that source's controller exiles a card from their hand at random. If it's a land card, you may put it onto the battlefield under your control. Otherwise, you may cast it without paying its mana cost."),
        ),
    )
}
