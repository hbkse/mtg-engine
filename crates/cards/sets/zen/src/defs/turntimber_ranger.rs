use crate::helpers::*;
use crate::ids::TURNTIMBER_RANGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Turntimber Ranger: Whenever this creature or another Ally you control enters, you may create a 2/2 green Wolf creature token. If you do, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURNTIMBER_RANGER,
        "Turntimber Ranger",
        "{3}{G}{G}",
        &["Elf", "Scout", "Ranger", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("zen", token_ids::WOLF_2_2_GREEN), 1),
                    Effect::plus_one_counters_on_self(1),
                ])),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may create a 2/2 green Wolf creature token. If you do, put a +1/+1 counter on this creature."),
    )
}
