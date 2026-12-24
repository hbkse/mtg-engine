use crate::helpers::*;
use crate::ids::LORD_OF_THE_PIT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lord of the Pit: Flying, trample
// At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't, this creature deals 7 damage to you.
pub fn card() -> CardDefinition {
    let others = || ObjectFilter::creature().you_control().other();
    CardDefinition::creature(
        LORD_OF_THE_PIT,
        "Lord of the Pit",
        "{4}{B}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        // Rule 701.21a: "if you can't" is having no other creature to
        // sacrifice.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(others()),
                    n: 1,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: others(),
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
