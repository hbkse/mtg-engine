use crate::helpers::*;
use crate::ids::ZURGO_AND_OJUTAI;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Zurgo and Ojutai: Flying, haste
// Zurgo and Ojutai has hexproof as long as it entered this turn.
// Whenever one or more Dragons you control deal combat damage to a player or battle, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. You may return one of those Dragons to its owner's hand.
pub fn card() -> CardDefinition {
    let dragons = || ObjectFilter::permanent().subtype("Dragon").you_control();
    // Rules 510.2 / 603.2c: once for each player and each battle dealt
    // combat damage by Dragons you control; "those Dragons" are the ones
    // that dealt it (`Objects::named("them")`).
    let to = |recipient: EventFilter| {
        Trigger::On(
            recipient
                .source(dragons())
                .with(EventPredicate::Combat(true)),
        )
    };
    CardDefinition::creature(
        ZURGO_AND_OJUTAI,
        "Zurgo and Ojutai",
        "{2}{U}{R}{W}",
        &["Orc", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                to(EventFilter::new(EventKind::RecipientDealtDamage).by(Who::Any)),
                to(EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::permanent().with_type(CardType::Battle))),
            ]),
            vec![],
            Effect::seq(vec![
                // "Those Dragons", kept past the cards moved below.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent()
                                .among(Objects::named("them")),
                            1,
                        ).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            ]),
        )
        .with_text("Whenever one or more Dragons you control deal combat damage to a player or battle, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. You may return one of those Dragons to its owner's hand."),
    )
}
