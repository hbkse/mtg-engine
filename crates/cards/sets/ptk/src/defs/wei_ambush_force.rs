use crate::ids::WEI_AMBUSH_FORCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wei Ambush Force: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_AMBUSH_FORCE,
        "Wei Ambush Force",
        "{1}{B}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(2, 0))
            .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
    )
}
