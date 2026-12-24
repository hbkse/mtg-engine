use crate::helpers::*;
use crate::ids::FRONTLINE_HEROISM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Frontline Heroism: When this enchantment enters, create a 1/1 red Soldier creature token with haste.
// Whenever you cast a spell that targets only a single creature you control, create a 1/1 red Soldier creature token with haste, then copy that spell. The copy targets that token.
/// Scryfall has no such token, so it's defined here (111.4).
fn soldier() -> CardDefinition {
    CardDefinition::creature_token("Soldier", &[Color::Red], &["Soldier"], 1, 1)
        .with_keywords(&[Keyword::Haste])
}

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FRONTLINE_HEROISM, "Frontline Heroism", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(soldier(), 1),
            )
            .with_text("When this enchantment enters, create a 1/1 red Soldier creature token with haste."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 115.9c: one creature you control is all it targets.
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().targets_only(creatures_you_control()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(soldier(), 1).named("created"),
                    // Rule 707.10e: no copy if the token isn't a legal target for it.
                    Effect::copy_spell_targeting(Objects::Triggering, Objects::named("created")),
                ]),
            )
            .with_text("Whenever you cast a spell that targets only a single creature you control, create a 1/1 red Soldier creature token with haste, then copy that spell. The copy targets that token."),
        )
}
