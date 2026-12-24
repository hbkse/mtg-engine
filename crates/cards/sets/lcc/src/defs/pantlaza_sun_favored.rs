use crate::ids::PANTLAZA_SUN_FAVORED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Pantlaza, Sun-Favored: Whenever Pantlaza or another Dinosaur you control enters, you may discover X, where X is that creature's toughness. Do this only once each turn. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PANTLAZA_SUN_FAVORED,
        "Pantlaza, Sun-Favored",
        "{2}{R}{G}{W}",
        &["Dinosaur"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .you_control()
                    .other(),
            ])),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 603.2h: used up once they decide to discover.
                    Effect::DoneOnceThisTurn,
                    Effect::discover(
                        PlayerRef::Controller,
                        Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Toughness,
                        },
                    ),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever Pantlaza or another Dinosaur you control enters, you may discover X, where X is that creature's toughness. Do this only once each turn."),
    )
}
