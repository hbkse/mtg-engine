use crate::helpers::*;
use crate::ids::LIEGE_OF_THE_PIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Liege of the Pit: Flying, trample
// At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't, this creature deals 7 damage to you.
// Morph {B}{B}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIEGE_OF_THE_PIT,
        "Liege of the Pit",
        "{5}{B}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::morph("{B}{B}{B}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Another creature must be sacrificed if there is one (no choice
            // to take the damage instead).
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(creatures_you_control().other()),
                    n: 1,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: creatures_you_control().other(),
                    count: Amount::Fixed(1),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(7),
                },
            ),
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't, this creature deals 7 damage to you."),
    )
}
