use crate::helpers::*;
use crate::ids::INNER_FLAME_IGNITER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Inner-Flame Igniter: {2}{R}: Creatures you control get +1/+0 until end of turn. If this is the third time this ability has resolved this turn, creatures you control gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNER_FLAME_IGNITER,
        "Inner-Flame Igniter",
        "{2}{R}",
        &["Elemental", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 3,
                    },
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::FirstStrike,
                    ),
                ),
            ]),
        )
        .with_text("{2}{R}: Creatures you control get +1/+0 until end of turn. If this is the third time this ability has resolved this turn, creatures you control gain first strike until end of turn."),
    )
}
