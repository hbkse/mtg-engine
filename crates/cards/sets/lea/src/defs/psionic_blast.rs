use crate::ids::PSIONIC_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Psionic Blast: Psionic Blast deals 4 damage to any target and 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSIONIC_BLAST, "Psionic Blast", "{2}{U}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(2)),
            ],
        )]),
    )
}
