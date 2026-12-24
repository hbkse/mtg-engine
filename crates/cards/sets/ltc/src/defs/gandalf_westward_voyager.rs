use crate::helpers::*;
use crate::ids::GANDALF_WESTWARD_VOYAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Gandalf, Westward Voyager: Whenever you cast a spell with mana value 5 or greater, each opponent reveals the top card of their library. If any of those cards shares a card type with that spell, copy that spell, you may choose new targets for the copy, and each opponent draws a card. Otherwise, you draw a card. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    // The revealed cards, wherever they are by then.
    let revealed = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("revealed"));
    CardDefinition::creature(GANDALF_WESTWARD_VOYAGER, "Gandalf, Westward Voyager", "{3}{G}{U}", &["Avatar", "Wizard"], 5, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "revealed",
                        Objects::TopOfLibrary {
                            of: PlayerRef::EachOpponent,
                            count: Box::new(Amount::Fixed(1)),
                        },
                    ),
                    Effect::Reveal(Objects::named("revealed")),
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .shares(SharedQuality::CardType, revealed()),
                        },
                        Effect::seq(vec![
                            Effect::copy_spell(Objects::Triggering),
                            Effect::DrawCards {
                                player: PlayerRef::EachOpponent,
                                count: Amount::Fixed(1),
                            },
                        ]),
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Whenever you cast a spell with mana value 5 or greater, each opponent reveals the top card of their library. If any of those cards shares a card type with that spell, copy that spell, you may choose new targets for the copy, and each opponent draws a card. Otherwise, you draw a card."),
        )
}
