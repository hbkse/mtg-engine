use crate::ids::JAYAS_IMMOLATING_INFERNO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jaya's Immolating Inferno: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Jaya's Immolating Inferno deals X damage to each of up to three targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        JAYAS_IMMOLATING_INFERNO,
        "Jaya's Immolating Inferno",
        "{X}{R}{R}",
    )
    .legendary()
    .spell(
        vec![TargetSpec::any_target().up_to(Amount::Fixed(3))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::X,
        },
    )
}
