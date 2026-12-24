use crate::ids::FLAME_WAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flame Wave: Flame Wave deals 4 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_WAVE, "Flame Wave", "{3}{R}{R}{R}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Target(0),
                DamageTo::Each(ObjectFilter::creature().controlled_by_target_or_its_controller(0)),
            ]),
            amount: Amount::Fixed(4),
        },
    )
}
