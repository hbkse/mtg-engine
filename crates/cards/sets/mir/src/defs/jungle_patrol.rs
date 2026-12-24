use crate::helpers::*;
use crate::ids::JUNGLE_PATROL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Jungle Patrol: {1}{G}, {T}: Create a 0/1 green Wall creature token with defender named Wood.
// Sacrifice a token named Wood: Add {R}.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let wood = CardDefinition::creature_token("Wood", &[Color::Green], &["Wall"], 0, 1)
        .with_keywords(&[Keyword::Defender]);
    CardDefinition::creature(
        JUNGLE_PATROL,
        "Jungle Patrol",
        "{3}{G}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::create_tokens(wood, 1),
        )
        .with_text("{1}{G}, {T}: Create a 0/1 green Wall creature token with defender named Wood."),
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .token(true)
                .named("Wood")
                .you_control(),
        )],
        Effect::add_mana(ManaType::Red),
    ))
}
