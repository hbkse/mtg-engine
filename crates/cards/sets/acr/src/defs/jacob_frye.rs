use crate::helpers::*;
use crate::ids::JACOB_FRYE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Jacob Frye: Partner with Evie Frye (When this creature enters, target player may put Evie into their hand from their library, then shuffle.)
// Whenever one or more Assassins you control deal combat damage to a player, exile up to one target Assassin card or card with freerunning from your graveyard. If you do, copy it. You may cast the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JACOB_FRYE, "Jacob Frye", "{2}{B}", &["Human", "Assassin"], 3, 2)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            // Rule 702.124j: "target player may search their library for a
            // card named [name], reveal it, put it into their hand, then
            // shuffle"; the rest matters only in Commander.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::search_library(
                                ObjectFilter::card_in_library().named("Evie Frye"),
                                1,
                                CardDestination::Hand,
                            )
                            .named("found"),
                            Effect::Reveal(Objects::named("found")),
                        ])),
                    }),
                },
            )
            .with_text("Partner with Evie Frye (When this creature enters, target player may put Evie into their hand from their library, then shuffle.)"),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(
                            ObjectFilter::permanent()
                                .subtype("Assassin")
                                .you_control(),
                        )
                        .by(Who::Any)
                        .with(EventPredicate::Combat(true)),
                ),
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        ObjectFilter::card_in_graveyard().subtype("Assassin"),
                        ObjectFilter::card_in_graveyard()
                            .with_keyword_ability(KeywordAbility::Freerunning, true),
                    ]))
                    .optional(),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::cast_copy_of(Objects::named("exiled"), false),
                ]),
            )
            .with_text("Whenever one or more Assassins you control deal combat damage to a player, exile up to one target Assassin card or card with freerunning from your graveyard. If you do, copy it. You may cast the copy."),
        )
}
