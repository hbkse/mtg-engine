use crate::ids::HIDETSUGUS_SECOND_RITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hidetsugu's Second Rite: If target player has exactly 10 life, Hidetsugu's Second Rite deals 10 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIDETSUGUS_SECOND_RITE, "Hidetsugu's Second Rite", "{3}{R}").spell(
        vec![TargetSpec::player()],
        Effect::when(
            Condition::AmountEquals {
                amount: Amount::LifeOf(PlayerRef::Target(0)),
                n: 10,
            },
            Effect::damage(10, 0),
        ),
    )
}
