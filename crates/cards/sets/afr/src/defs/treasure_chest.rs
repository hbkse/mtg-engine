use crate::helpers::*;
use crate::ids::TREASURE_CHEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Treasure Chest: {4}, Sacrifice this artifact: Roll a d20.
// 1 | Trapped! — You lose 3 life.
// 2—9 | Create five Treasure tokens.
// 10—19 | You gain 3 life and draw three cards.
// 20 | Search your library for a card. If it's an artifact card, you may put it onto the battlefield. Otherwise, put that card into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TREASURE_CHEST, "Treasure Chest", "{3}")
        // Rules 706.3a / 701.23.
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::SacrificeThis],
                vec![],
                Effect::roll_die(
                    20,
                    vec![
                        (
                            1,
                            1,
                            Effect::LoseLife {
                                player: PlayerRef::Controller,
                                amount: Amount::Fixed(3),
                            },
                        ),
                        (
                            2,
                            9,
                            Effect::create_tokens(token("afr", token_ids::TREASURE), 5),
                        ),
                        (
                            10,
                            19,
                            Effect::seq(vec![Effect::gain_life(3), Effect::draw(3)]),
                        ),
                        (
                            20,
                            20,
                            Effect::seq(vec![
                                // The found card stays in the library until it
                                // goes where its type says; the shuffle follows.
                                Effect::search_library(
                                    ObjectFilter::card_in_library(),
                                    1,
                                    CardDestination::Stay,
                                )
                                .without_shuffle()
                                .named("found"),
                                Effect::if_else(
                                    Condition::Matches {
                                        what: Objects::named("found"),
                                        filter: ObjectFilter::in_zone(FilterZone::Any)
                                            .with_type(CardType::Artifact),
                                    },
                                    // "You may put it onto the battlefield ...
                                    // Otherwise, put it into your hand": one
                                    // choice between the two.
                                    Effect::ChoiceOf(vec![
                                        Effect::PutOntoBattlefield {
                                            what: Objects::named("found"),
                                            owner_controls: false,
                                            under: None,
                                            attached_to: None,
                                            tapped: false,
                                            counters: vec![],
                                        },
                                        Effect::ReturnToHand(Objects::named("found")),
                                    ]),
                                    Effect::ReturnToHand(Objects::named("found")),
                                ),
                                Effect::Shuffle {
                                    player: PlayerRef::Controller,
                                },
                            ]),
                        ),
                    ],
                ),
            )
            .with_text("{4}, Sacrifice this artifact: Roll a d20."),
        )
}
