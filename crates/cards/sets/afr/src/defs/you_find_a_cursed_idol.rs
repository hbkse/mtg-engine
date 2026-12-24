use crate::helpers::*;
use crate::ids::YOU_FIND_A_CURSED_IDOL;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// You Find a Cursed Idol: Choose one —
// • Smash It — Destroy target artifact.
// • Lift the Curse — Destroy target enchantment.
// • Steal Its Eyes — Create a Treasure token and venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(YOU_FIND_A_CURSED_IDOL, "You Find a Cursed Idol", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
                Effect::venture(),
            ]),
        ),
    ])
}
