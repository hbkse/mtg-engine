use crate::helpers::*;
use crate::ids::PARAGON_OF_MODERNITY;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaSpent, Objects};

// Paragon of Modernity: Flying
// {3}: This creature gets +1/+1 until end of turn. If exactly three colors of mana were spent to activate this ability, put a +1/+1 counter on it instead.
pub fn card() -> CardDefinition {
    let three_colors = Condition::AmountEquals {
        amount: Amount::ManaSpentToActivate(ManaSpent::Colors),
        n: 3,
    };
    CardDefinition::creature(
        PARAGON_OF_MODERNITY,
        "Paragon of Modernity",
        "{4}",
        &["Angel", "Warrior"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::if_else(
                three_colors,
                plus_one_counter(Objects::This),
                Effect::pump_self(1, 1),
            ),
        )
        .with_text("{3}: This creature gets +1/+1 until end of turn. If exactly three colors of mana were spent to activate this ability, put a +1/+1 counter on it instead."),
    )
}
