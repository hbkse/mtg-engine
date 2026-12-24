use crate::ids::PUNCTURE_BLAST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Puncture Blast: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Puncture Blast deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNCTURE_BLAST, "Puncture Blast", "{2}{R}")
        .with_keywords(&[Keyword::Wither])
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
}
