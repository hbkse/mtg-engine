use crate::helpers::*;
use crate::ids::JAMURAAN_LION;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jamuraan Lion: {W}, {T}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JAMURAAN_LION, "Jamuraan Lion", "{2}{W}", &["Cat"], 3, 1).with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{W}, {T}: Target creature can't block this turn."),
    )
}
