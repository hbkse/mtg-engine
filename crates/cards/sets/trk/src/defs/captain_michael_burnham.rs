use crate::helpers::*;
use crate::ids::CAPTAIN_MICHAEL_BURNHAM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Captain Michael Burnham: Trample
// Landfall — Whenever a land you control enters, Captain Burnham deals 1 damage to each opponent. If this is the second time this ability has resolved this turn, put a +1/+1 counter on Captain Burnham.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_MICHAEL_BURNHAM,
        "Captain Michael Burnham",
        "{2}{R}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                damage_each_opponent(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    plus_one_counter(Objects::This),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, Captain Burnham deals 1 damage to each opponent. If this is the second time this ability has resolved this turn, put a +1/+1 counter on Captain Burnham."),
    )
}
