use crate::helpers::*;
use crate::ids::KATARA_WATER_TRIBES_HOPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Katara, Water Tribe's Hope: Vigilance
// When Katara enters, create a 1/1 white Ally creature token.
// Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn. X can't be 0. Activate only during your turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_WATER_TRIBES_HOPE,
        "Katara, Water Tribe's Hope",
        "{2}{W}{U}{U}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tla", token_ids::ALLY), 1),
        )
        .with_text("When Katara enters, create a 1/1 white Ally creature token."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rules 107.3a / 602.2b: "X can't be 0" is checked with the X
            // announced as it's activated.
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 1,
                },
            ])),
            ..ActivatedAbility::new(
                vec![Cost::waterbend("{X}")],
                vec![],
                Effect::set_base_power_toughness(Objects::Matching(creatures_you_control()), Amount::X, Amount::X, true),
            )
        })
        .with_text("Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn. X can't be 0. Activate only during your turn."),
    )
}
