use crate::helpers::*;
use crate::ids::MORDOR_TREBUCHET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Mordor Trebuchet: Defender
// Whenever you attack with one or more Goblins and/or Orcs, create a 2/1 colorless Construct artifact creature token with flying named Ballistic Boulder that's tapped and attacking. Sacrifice that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORDOR_TREBUCHET,
        "Mordor Trebuchet",
        "{2}{B}",
        &["Wall"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::permanent().subtype("Goblin").subtype("Orc"),
                1,
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("ltr", token_ids::BALLISTIC_BOULDER), 1)
                    .tokens_tapped()
                    .named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                // Rules 603.7c / 511.2: "that token", as the end of combat
                // step begins.
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
        .with_text("Whenever you attack with one or more Goblins and/or Orcs, create a 2/1 colorless Construct artifact creature token with flying named Ballistic Boulder that's tapped and attacking. Sacrifice that token at end of combat."),
    )
}
