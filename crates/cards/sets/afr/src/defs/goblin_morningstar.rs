use crate::helpers::*;
use crate::ids::GOBLIN_MORNINGSTAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Morningstar: Equipped creature gets +1/+0 and has trample.
// Equip {1}{R}
// When this Equipment enters, roll a d20.
// 1—9 | Create a 1/1 red Goblin creature token.
// 10—20 | Create a 1/1 red Goblin creature token, then attach this Equipment to it.
pub fn card() -> CardDefinition {
    let goblin = || Effect::create_tokens(token("afr", token_ids::GOBLIN_1_1_RED), 1);
    CardDefinition::equipment(GOBLIN_MORNINGSTAR, "Goblin Morningstar", "{1}{R}", "{1}{R}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(
            Ability::when_enters(Effect::roll_die(
                20,
                vec![
                    (1, 9, goblin()),
                    (
                        10,
                        20,
                        Effect::seq(vec![
                            goblin().named("created"),
                            Effect::Attach {
                                what: Objects::This,
                                to: Objects::named("created"),
                            },
                        ]),
                    ),
                ],
            ))
            .with_text("When this Equipment enters, roll a d20."),
        )
}
