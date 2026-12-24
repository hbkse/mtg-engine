use crate::ids::DIVINE_DEFLECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divine Deflection: Prevent the next X damage that would be dealt to you and/or permanents you control this turn. If damage is prevented this way, Divine Deflection deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_DEFLECTION, "Divine Deflection", "{X}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::DamageShield(
            DamageShield::to(DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::Controller),
                DamageTo::Each(ObjectFilter::permanent().you_control()),
            ]))
            .next(Amount::X)
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            }),
        ),
    )
}
