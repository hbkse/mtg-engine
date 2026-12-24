use crate::helpers::*;
use crate::ids::SCREAMING_SWARM;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Screaming Swarm: Flying
// Whenever you attack with one or more creatures, target player mills that many cards. (To mill a card, a player puts the top card of their library into their graveyard.)
// {2}{U}: Put this card from your graveyard into your library second from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREAMING_SWARM,
        "Screaming Swarm",
        "{5}{U}",
        &["Bird", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever you attack with one or more creatures, target player mills that many cards.",
        ),
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}{U}")],
        Effect::PutIntoLibrary {
            what: Objects::This,
            position: LibraryPosition::NthFromTop(2),
        },
        None,
        "{2}{U}: Put this card from your graveyard into your library second from the top.",
    ))
}
