use crate::ids::BREAK_OUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Break Out: Look at the top six cards of your library. You may reveal a creature card from among them. If that card has mana value 2 or less, you may put it onto the battlefield and it gains haste until end of turn. If you didn't put the revealed card onto the battlefield this way, put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREAK_OUT, "Break Out", "{R}{G}").spell(
        vec![],
        Effect::seq(vec![
            // The revealed card stays in the library until it goes where
            // its mana value says.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // Rule 701.20a.
            Effect::Reveal(Objects::named("taken")).named("revealed"),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("revealed"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
                },
                // "You may put it onto the battlefield ... If you didn't, put
                // it into your hand": one choice between the two.
                Effect::ChoiceOf(vec![
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::named("revealed"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }
                        .named("entered"),
                        Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                    ]),
                    Effect::ReturnToHand(Objects::named("revealed")),
                ]),
                Effect::ReturnToHand(Objects::named("revealed")),
            ),
        ]),
    )
}
