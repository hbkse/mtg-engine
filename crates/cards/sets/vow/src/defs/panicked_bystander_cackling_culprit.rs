use crate::helpers::*;
use crate::ids::PANICKED_BYSTANDER_CACKLING_CULPRIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;

// Panicked Bystander: Whenever this creature or another creature you control dies, you gain 1 life.
// At the beginning of your end step, if you gained 3 or more life this turn, transform this creature.
// // Cackling Culprit: Whenever this creature or another creature you control dies, you gain 1 life.
// {1}{B}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let dies = || {
        Ability::triggered(
            Trigger::dies(this_or(creatures_you_control())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature or another creature you control dies, you gain 1 life.")
    };
    CardDefinition::creature(
        PANICKED_BYSTANDER_CACKLING_CULPRIT,
        "Panicked Bystander",
        "{1}{W}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_ability(dies())
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if you gained 3 or more life this turn, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            PANICKED_BYSTANDER_CACKLING_CULPRIT,
            "Cackling Culprit",
            "",
            &["Human", "Rogue"],
            3,
            5,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(dies())
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            )
            .with_text("{1}{B}: This creature gains deathtouch until end of turn."),
        ),
    )
}
