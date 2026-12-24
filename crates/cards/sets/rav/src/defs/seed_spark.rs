use crate::helpers::*;
use crate::ids::SEED_SPARK;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seed Spark: Destroy target artifact or enchantment. If {G} was spent to cast this spell, create two 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEED_SPARK, "Seed Spark", "{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                spent(ManaType::Green),
                Effect::create_tokens(token("rav", token_ids::SAPROLING), 2),
            ),
        ]),
    )
}
