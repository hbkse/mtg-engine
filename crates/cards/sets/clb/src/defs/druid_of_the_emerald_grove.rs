use crate::helpers::*;
use crate::ids::DRUID_OF_THE_EMERALD_GROVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Druid of the Emerald Grove: When this creature enters, search your library for up to two basic land cards and reveal them, then roll a d20.
// 9 or less | Put those cards into your hand, then shuffle.
// 10—19 | Put one of those cards onto the battlefield tapped and the other into your hand, then shuffle.
// 20+ | Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    let onto_battlefield = |what: Objects| Effect::PutOntoBattlefield {
        what,
        owner_controls: false,
        tapped: true,
        counters: vec![],
        under: None,
        attached_to: None,
    };
    let shuffle = || Effect::Shuffle {
        player: PlayerRef::Controller,
    };
    CardDefinition::creature(DRUID_OF_THE_EMERALD_GROVE, "Druid of the Emerald Grove", "{3}{G}", &["Dwarf", "Druid"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 701.24a: it shuffles once, after the roll.
                search_basic_lands(2, CardDestination::Stay)
                    .without_shuffle()
                    .named("found"),
                Effect::Reveal(Objects::named("found")),
                // Rules 706.1 / 706.3a.
                Effect::roll_die(
                    20,
                    vec![
                        (
                            10,
                            19,
                            Effect::seq(vec![
                                Effect::choose_objects(PlayerRef::Controller, found(), 1)
                                    .named("chosen"),
                                onto_battlefield(Objects::named("chosen")),
                                Effect::ReturnToHand(Objects::Matching(
                                    found().other_than(Objects::named("chosen")),
                                )),
                                shuffle(),
                            ]),
                        ),
                        (
                            20,
                            i32::MAX,
                            Effect::seq(vec![onto_battlefield(Objects::named("found")), shuffle()]),
                        ),
                    ],
                )
                .die_result_at_most(
                    9,
                    Effect::seq(vec![Effect::ReturnToHand(Objects::named("found")), shuffle()]),
                ),
            ]))
            .with_text("When this creature enters, search your library for up to two basic land cards and reveal them, then roll a d20."),
        )
}
