use crate::ids::TRAVELING_MINISTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Traveling Minister: {T}: Target creature gets +1/+0 until end of turn. You gain 1 life. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAVELING_MINISTER, "Traveling Minister", "{W}", &["Human", "Cleric"], 1, 1).with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::pump(0, 1, 0), Effect::gain_life(1)]),
        )
        .with_text("{T}: Target creature gets +1/+0 until end of turn. You gain 1 life. Activate only as a sorcery."),
    )
}
