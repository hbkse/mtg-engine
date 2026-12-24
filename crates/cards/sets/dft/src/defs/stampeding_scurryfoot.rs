use crate::helpers::*;
use crate::ids::STAMPEDING_SCURRYFOOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stampeding Scurryfoot: Exhaust — {3}{G}: Put a +1/+1 counter on this creature. Create a 3/3 green Elephant creature token. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAMPEDING_SCURRYFOOT,
        "Stampeding Scurryfoot",
        "{G}",
        &["Mouse"],
        1,
        1,
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{3}{G}"))],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::create_tokens(token("dft", token_ids::ELEPHANT_3_3_GREEN), 1),
            ]),
            false,
        )
        .with_text("Exhaust — {3}{G}: Put a +1/+1 counter on this creature. Create a 3/3 green Elephant creature token."),
    )
}
