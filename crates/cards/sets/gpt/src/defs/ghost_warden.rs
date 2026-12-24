use crate::ids::GHOST_WARDEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ghost Warden: {T}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOST_WARDEN, "Ghost Warden", "{1}{W}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("{T}: Target creature gets +1/+1 until end of turn."),
        )
}
