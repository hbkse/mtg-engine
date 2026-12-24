use crate::helpers::*;
use crate::ids::DIAMOND_KALEIDOSCOPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Diamond Kaleidoscope: {3}, {T}: Create a 0/1 colorless Prism artifact creature token.
// Sacrifice a Prism token: Add one mana of any color.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let prism = CardDefinition::creature_token("Prism", &[], &["Prism"], 0, 1)
        .also_type(CardType::Artifact);
    CardDefinition::artifact(DIAMOND_KALEIDOSCOPE, "Diamond Kaleidoscope", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::create_tokens(prism, 1),
            )
            .with_text("{3}, {T}: Create a 0/1 colorless Prism artifact creature token."),
        )
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .token(true)
                    .subtype("Prism")
                    .you_control(),
            )],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
