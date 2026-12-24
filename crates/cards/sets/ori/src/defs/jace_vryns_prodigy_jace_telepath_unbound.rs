use crate::helpers::*;
use crate::ids::JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace, Vryn's Prodigy: {T}: Draw a card, then discard a card. If there are five or more cards in your graveyard, exile Jace, then return him to the battlefield transformed under his owner's control.
// // Jace, Telepath Unbound: +1: Up to one target creature gets -2/-0 until your next turn.
// −3: You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile it instead.
// −9: You get an emblem with "Whenever you cast a spell, target opponent mills five cards."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND,
        "Jace, Vryn's Prodigy",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                loot(),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_graveyard().you_own()),
                        n: 5,
                    },
                    // Rule 712.11a; "him" is the permanent, not a card he
                    // became after leaving (400.7).
                    Effect::seq(vec![
                        Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                        Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
                    ]),
                ),
            ]),
        )
        .with_text("{T}: Draw a card, then discard a card. If there are five or more cards in your graveyard, exile Jace, then return him to the battlefield transformed under his owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND,
            "Jace, Telepath Unbound",
            "",
            "Jace",
            5,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -2, 0))),
            )
            .with_text("+1: Up to one target creature gets -2/-0 until your next turn."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::object(
                    instant_or_sorcery_in_your_graveyard(),
                )],
                // Rule 601.3: a permission to cast it; 614.1a: the
                // replacement comes with it.
                Effect::MayPlay {
                    what: Objects::Target(0),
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
            .with_text("−3: You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile it instead."),
        )
        .with_ability(
            Ability::loyalty(
                -9,
                vec![],
                Effect::CreateEmblem {
                    abilities: vec![Ability::triggered(
                        Trigger::casts(Who::You, ObjectFilter::spell()),
                        vec![TargetSpec::opponent()],
                        Effect::Mill {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(5),
                        },
                    )
                    .with_text("Whenever you cast a spell, target opponent mills five cards.")],
                    player: PlayerRef::Controller,
                },
            )
            .with_text("−9: You get an emblem with \"Whenever you cast a spell, target opponent mills five cards.\""),
        ),
    )
}
