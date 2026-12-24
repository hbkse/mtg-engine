use crate::helpers::*;
use crate::ids::ZAFFAI_THUNDER_CONDUCTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
// Zaffai, Thunder Conductor: Magecraft — Whenever you cast or copy an instant or sorcery spell, scry 1. If that spell's mana value is 5 or greater, create a 4/4 blue and red Elemental creature token. If that spell's mana value is 10 or greater, Zaffai deals 10 damage to an opponent chosen at random.
pub fn card() -> CardDefinition {
    let mana_value_at_least = |n| Condition::AmountAtLeast {
        amount: that_spells_mana_value(),
        n,
    };
    CardDefinition::creature(ZAFFAI_THUNDER_CONDUCTOR, "Zaffai, Thunder Conductor", "{2}{U}{R}", &["Human", "Shaman"], 1, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    Effect::when(
                        mana_value_at_least(5),
                        Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
                    ),
                    // With two players, the opponent chosen at random is the
                    // only one.
                    Effect::when(mana_value_at_least(10), each_opponent_damage(10)),
                ]),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, scry 1. If that spell's mana value is 5 or greater, create a 4/4 blue and red Elemental creature token. If that spell's mana value is 10 or greater, Zaffai deals 10 damage to an opponent chosen at random."),
        )
}
