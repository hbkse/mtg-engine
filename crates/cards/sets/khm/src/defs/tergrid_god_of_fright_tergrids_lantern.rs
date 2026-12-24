use crate::helpers::*;
use crate::ids::TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tergrid, God of Fright: Menace
// Whenever an opponent sacrifices a nontoken permanent or discards a permanent card, you may put that card from a graveyard onto the battlefield under your control.
// // Tergrid's Lantern: {T}: Target player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.
// {3}{B}: Untap Tergrid's Lantern.
pub fn card() -> CardDefinition {
    let id = TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN;
    CardDefinition::creature(
        id.clone(),
        "Tergrid, God of Fright",
        "{3}{B}{B}",
        &["God"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(mtg_engine_core::event::EventKind::Sacrificed)
                        .by(Who::Opponent)
                        .object(ObjectFilter::permanent().token(false)),
                ),
                Trigger::On(
                    EventFilter::discarded(Who::Opponent).object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&mtg_engine_core::card::CardType::PERMANENT_TYPES),
                    ),
                ),
            ]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                }),
            },
        )
        .with_text("Whenever an opponent sacrifices a nontoken permanent or discards a permanent card, you may put that card from a graveyard onto the battlefield under your control."),
    )
    .with_modal_back_face(
        CardDefinition::artifact(id, "Tergrid's Lantern", "{3}{B}")
            .legendary()
            .with_ability(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::player()],
                    Effect::PayOrElse {
                        payer: PlayerRef::Target(0),
                        cost: ResolutionCost::SacrificeOrDiscard {
                            sacrifice: nonland_permanent(),
                            discard: ObjectFilter::card_in_hand(),
                        },
                        then: None,
                        otherwise: Some(Box::new(lose(3, PlayerRef::Target(0)))),
                    },
                )
                .with_text("{T}: Target player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card."),
            )
            .with_ability(
                Ability::activated(
                    vec![mana("{3}{B}")],
                    vec![],
                    Effect::Untap(Objects::This),
                )
                .with_text("{3}{B}: Untap Tergrid's Lantern."),
            ),
    )
}
