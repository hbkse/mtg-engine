use crate::helpers::*;
use crate::ids::LILIANA_DREADHORDE_GENERAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Liliana, Dreadhorde General: Whenever a creature you control dies, draw a card. +1: Create a 2/2 black Zombie creature token. −4: Each player sacrifices two creatures of their choice. −9: Each opponent chooses a permanent they control of each permanent type and sacrifices the rest.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_DREADHORDE_GENERAL,
        "Liliana, Dreadhorde General",
        "{4}{B}{B}",
        "Liliana",
        6,
    )
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control()),
        vec![],
        Effect::draw(1),
    ).with_text("Whenever a creature you control dies, draw a card."))
    .with_ability(Ability::loyalty(
        1,
        vec![],
        Effect::create_tokens(token("fdn", token_ids::ZOMBIE_2_2_BLACK), 1),
    ).with_text("+1: Create a 2/2 black Zombie creature token."))
    .with_ability(Ability::loyalty(
        -4,
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: mtg_engine_core::effect::Amount::Fixed(2),
        },
    ).with_text("−4: Each player sacrifices two creatures of their choice."))
    .with_ability(Ability::loyalty(
        -9,
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::permanent().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: true,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::sacrifice_by(Objects::Matching(
                    ObjectFilter::permanent()
                        .controlled_by_that_player()
                        .other_than(Objects::named("chosen")),
                ), PlayerRef::ThatPlayer),
            ])),
        },
    ).with_text("−9: Each opponent chooses a permanent they control of each permanent type and sacrifices the rest."))
}
