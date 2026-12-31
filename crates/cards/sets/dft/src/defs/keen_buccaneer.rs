use crate::helpers::*;
use crate::ids::KEEN_BUCCANEER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Keen Buccaneer: Vigilance
// Exhaust — {1}{U}: Draw a card, then discard a card. Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEN_BUCCANEER,
        "Keen Buccaneer",
        "{2}{U}",
        &["Octopus", "Pirate"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{1}{U}"))],
            vec![],
            Effect::seq(vec![
                draw_then_discard(1, 1),
                Effect::plus_one_counters_on_self(1),
            ]),
            false,
        )
        .with_text("Exhaust — {1}{U}: Draw a card, then discard a card. Put a +1/+1 counter on this creature."),
    )
}
