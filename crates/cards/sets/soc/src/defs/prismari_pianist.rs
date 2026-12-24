use crate::helpers::*;
use crate::ids::PRISMARI_PIANIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Prismari Pianist: Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Elemental creature token. If that spell's mana value is 5 or greater, create three of those tokens instead.
pub fn card() -> CardDefinition {
    let elementals = |n| Effect::create_tokens(token("soc", token_ids::ELEMENTAL_1_1_BLUE_RED), n);
    CardDefinition::creature(
        PRISMARI_PIANIST,
        "Prismari Pianist",
        "{1}{R}{R}",
        &["Djinn", "Bard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: that_spells_mana_value(),
                    n: 5,
                },
                elementals(3),
                elementals(1),
            ),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Elemental creature token. If that spell's mana value is 5 or greater, create three of those tokens instead."),
    )
}
