use crate::ids::REPULSOR_BLAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Repulsor Blast: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Repulsor Blast deals 5 damage to target creature. If this spell was cast using teamwork, it also deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPULSOR_BLAST, "Repulsor Blast", "{3}{R}")
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(5, 0),
                Effect::when(
                    Condition::CastUsingTeamwork,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Fixed(2),
                    },
                ),
            ]),
        )
}
