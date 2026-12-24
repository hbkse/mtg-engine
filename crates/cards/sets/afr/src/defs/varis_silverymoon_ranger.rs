use crate::helpers::*;
use crate::ids::VARIS_SILVERYMOON_RANGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Varis, Silverymoon Ranger: Reach, ward {1}
// Whenever you cast a creature or planeswalker spell, venture into the dungeon. This ability triggers only once each turn. (To venture into the dungeon, enter the first room or advance to the next room.)
// Whenever you complete a dungeon, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VARIS_SILVERYMOON_RANGER,
        "Varis, Silverymoon Ranger",
        "{1}{G}{G}",
        &["Human", "Elf", "Ranger"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::ward("{1}", 0))
    // Rules 603.2 / 701.49.
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
            ),
            vec![],
            Effect::venture(),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever you cast a creature or planeswalker spell, venture into the dungeon. This ability triggers only once each turn."),
    )
    // Rule 309.7.
    .with_ability(
        Ability::triggered(
            Trigger::completes_dungeon(Who::You),
            vec![],
            Effect::create_tokens(token("afr", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("Whenever you complete a dungeon, create a 2/2 green Wolf creature token."),
    )
}
