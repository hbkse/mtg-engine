use crate::helpers::*;
use crate::ids::VORINCLEX_THE_GRAND_EVOLUTION;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Reach, Trample},
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vorinclex: Reach, trample
// When Vorinclex enters, search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle.
// {6}{G}{G}: Exile Vorinclex, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // The Grand Evolution: (As this Saga enters and after your draw step, add a lore counter.)
// I — Mill ten cards. Put up to two creature cards from among the milled cards onto the battlefield.
// II — Distribute seven +1/+1 counters among any number of target creatures you control.
// III — Until end of turn, creatures you control gain "{1}: This creature fights target creature you don't control." Exile this Saga, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORINCLEX_THE_GRAND_EVOLUTION,
        "Vorinclex",
        "{3}{G}{G}",
        &["Phyrexian", "Praetor"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Reach, Trample])
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().subtype("Forest"),
            2,
            CardDestination::Hand,
        ))
        .with_text("When Vorinclex enters, search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{6}{G}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("{6}{G}{G}: Exile Vorinclex, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(VORINCLEX_THE_GRAND_EVOLUTION, "The Grand Evolution", "")
            .with_color_indicator(&[Color::Green])
            .with_ability(
                Ability::chapter(
                    &[1],
                    vec![],
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(10),
                        }.named("milled"),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Those(Objects::named("milled")),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                            min: 0,
                            max: 2,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                )
                .with_text("I — Mill ten cards. Put up to two creature cards from among the milled cards onto the battlefield."),
            )
            .with_ability(
                Ability::chapter(
                    &[2],
                    vec![TargetSpec::creature().you_control().divided(7)],
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    },
                )
                .with_text("II — Distribute seven +1/+1 counters among any number of target creatures you control."),
            )
            .with_ability(
                Ability::chapter(
                    &[3],
                    vec![],
                    Effect::seq(vec![
                        // Rule 611.2c: the creatures are fixed as it resolves.
                        Effect::gain_ability(
                            Objects::Matching(creatures_you_control()),
                            Ability::activated(
                                vec![mana("{1}")],
                                vec![TargetSpec::creature().opponent_controls()],
                                Effect::Fight {
                                    a: Objects::This,
                                    b: Objects::Target(0),
                                },
                            )
                            .with_text("{1}: This creature fights target creature you don't control."),
                        ),
                        Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                        // Rule 712.11: front face up.
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ]),
                )
                .with_text("III — Until end of turn, creatures you control gain \"{1}: This creature fights target creature you don't control.\" Exile this Saga, then return it to the battlefield (front face up)."),
            ),
    )
}
