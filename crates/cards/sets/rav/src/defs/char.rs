use crate::ids::CHAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Char: Char deals 4 damage to any target and 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAR, "Char", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        // Rule 120.3: both amounts dealt at the same time.
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(2)),
            ],
        ),
    )
}
