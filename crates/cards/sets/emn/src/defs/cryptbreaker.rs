use crate::helpers::*;
use crate::ids::CRYPTBREAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cryptbreaker: {1}{B}, {T}, Discard a card: Create a 2/2 black Zombie creature token.
// Tap three untapped Zombies you control: You draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPTBREAKER, "Cryptbreaker", "{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::create_tokens(token("emn", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("{1}{B}, {T}, Discard a card: Create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent().subtype("Zombie").you_control(),
                    3,
                )],
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("Tap three untapped Zombies you control: You draw a card and lose 1 life."),
        )
}
