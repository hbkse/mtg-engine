use crate::ids::CONSIGN_TO_THE_PIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Consign to the Pit: Destroy target creature. Consign to the Pit deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONSIGN_TO_THE_PIT, "Consign to the Pit", "{5}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
