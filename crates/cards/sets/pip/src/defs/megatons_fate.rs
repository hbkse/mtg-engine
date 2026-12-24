use crate::helpers::*;
use crate::ids::MEGATONS_FATE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Megaton's Fate: Choose one —
// • Disarm — Destroy target artifact. Create four Treasure tokens.
// • Detonate — Megaton's Fate deals 8 damage to each creature. Each player gets four rad counters.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MEGATONS_FATE, "Megaton's Fate", "{5}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens(token("pip", token_ids::TREASURE), 4),
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(8),
                },
                Effect::rad_counters(PlayerRef::EachPlayer, 4),
            ]),
        ),
    ])
}
