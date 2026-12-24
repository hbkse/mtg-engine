use crate::ids::REITERATING_BOLT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::TargetSpec;

// Reiterating Bolt: Replicate—Pay {E}{E}{E}. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Reiterating Bolt deals 3 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REITERATING_BOLT, "Reiterating Bolt", "{1}{R}")
        .with_ability(Ability::replicate_energy(3))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(3, DamageTo::Target(0)),
        )
}
