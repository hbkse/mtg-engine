use crate::helpers::*;
use crate::ids::THE_FRIGHTFUL_FOUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// The Frightful Four: Menace
// Whenever an opponent casts their first noncreature spell each turn, that player loses life equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FRIGHTFUL_FOUR,
        "The Frightful Four",
        "{3}{B}",
        &["Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, noncreature_spell(), 1),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: that_spells_mana_value(),
            },
        )
        .with_text("Whenever an opponent casts their first noncreature spell each turn, that player loses life equal to that spell's mana value."),
    )
}
