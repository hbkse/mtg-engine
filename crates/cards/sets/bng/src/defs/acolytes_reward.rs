use crate::ids::ACOLYTES_REWARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Acolyte's Reward: Prevent the next X damage that would be dealt to target creature this turn, where X is your devotion to white. If damage is prevented this way, Acolyte's Reward deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACOLYTES_REWARD, "Acolyte's Reward", "{1}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::any_target().separate_word(),
        ],
        // Rule 615.5: the follow-up happens as damage is prevented; X is
        // fixed as the spell resolves.
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Devotion(vec![Color::White]))
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::EventAmount,
            })
            .effect(),
    )
}
