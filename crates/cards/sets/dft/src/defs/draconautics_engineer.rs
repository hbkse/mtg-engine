use crate::helpers::*;
use crate::ids::DRACONAUTICS_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Draconautics Engineer: Exhaust — {R}: Other creatures you control gain haste until end of turn. Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
// Exhaust — {3}{R}: Create a 4/4 red Dinosaur Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRACONAUTICS_ENGINEER,
        "Draconautics Engineer",
        "{1}{R}",
        &["Goblin", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::exhaust(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().other()),
                    Keyword::Haste,
                ),
                Effect::plus_one_counters_on_self(1),
            ]),
            false,
        )
        .with_text("Exhaust — {R}: Other creatures you control gain haste until end of turn. Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::exhaust(
            vec![mana("{3}{R}")],
            vec![],
            Effect::create_tokens(token("dft", token_ids::DINOSAUR_DRAGON), 1),
            false,
        )
        .with_text("Exhaust — {3}{R}: Create a 4/4 red Dinosaur Dragon creature token with flying."),
    )
}
