use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_BEASTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keeper of the Beasts: {G}, {T}: Choose target opponent who controls more creatures than you do as you activate this ability. Create a 2/2 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_BEASTS,
        "Keeper of the Beasts",
        "{G}{G}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::opponent_who_as_chosen(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                        Box::new(count(creatures_you_control())),
                    ),
                    n: 1,
                },
            )],
            Effect::create_tokens(
                CardDefinition::creature_token("Beast", &[Color::Green], &["Beast"], 2, 2),
                1,
            ),
        )
        .with_text("{G}, {T}: Choose target opponent who controls more creatures than you do as you activate this ability. Create a 2/2 green Beast creature token."),
    )
}
