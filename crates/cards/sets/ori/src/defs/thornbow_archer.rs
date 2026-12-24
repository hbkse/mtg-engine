use crate::helpers::*;
use crate::ids::THORNBOW_ARCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Thornbow Archer: Whenever this creature attacks, each opponent who doesn't control an Elf loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNBOW_ARCHER,
        "Thornbow Archer",
        "{B}",
        &["Elf", "Archer"],
        1,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::permanent()
                            .subtype("Elf")
                            .controlled_by_that_player(),
                    ),
                    n: 1,
                })),
                lose(1, PlayerRef::ThatPlayer),
            )),
        })
        .with_text("Whenever this creature attacks, each opponent who doesn't control an Elf loses 1 life."),
    )
}
