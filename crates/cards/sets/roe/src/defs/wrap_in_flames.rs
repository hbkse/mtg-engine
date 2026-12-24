use crate::ids::WRAP_IN_FLAMES;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wrap in Flames: Wrap in Flames deals 1 damage to each of up to three target creatures. Those creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRAP_IN_FLAMES, "Wrap in Flames", "{3}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            },
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        ]),
    )
}
