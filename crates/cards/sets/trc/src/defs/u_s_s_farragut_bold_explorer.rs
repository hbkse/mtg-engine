use crate::helpers::*;
use crate::ids::U_S_S_FARRAGUT_BOLD_EXPLORER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// U.S.S. Farragut, Bold Explorer: Landfall — Whenever a land you control enters, you may put a creature card from your hand onto the battlefield. That creature gains haste. At the beginning of the next end step, put it on the bottom of your library. When you do, draw a card.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(U_S_S_FARRAGUT_BOLD_EXPLORER, "U.S.S. Farragut, Bold Explorer", "{6}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)

        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("creature"),
                    gains_keyword_indefinitely(Objects::named("creature"), Keyword::Haste),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("creature"),
                            n: 1,
                        },
                        at_next_end_step(Effect::seq(vec![
                            Effect::PutIntoLibrary {
                                what: Objects::named("creature"),
                                position: LibraryPosition::Bottom,
                            }
                            .named("put"),
                            // Rule 603.12: "when you do", only if it was put
                            // there.
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::named("put"),
                                    n: 1,
                                },
                                Effect::ReflexiveTrigger {
                                    targets: vec![],
                                    effect: Box::new(Effect::draw(1)),
                                },
                            ),
                        ])),
                    ),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, you may put a creature card from your hand onto the battlefield. That creature gains haste. At the beginning of the next end step, put it on the bottom of your library. When you do, draw a card."),
        )
        .with_ability(Ability::station())
        .station_symbol(7, vec![Ability::Keyword(Keyword::Flying)], true)
}
