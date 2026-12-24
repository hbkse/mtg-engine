use crate::ids::MALICIOUS_INTENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Malicious Intent: Enchant creature
// Enchanted creature has "{T}: Target creature can't block this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MALICIOUS_INTENT,
        "Malicious Intent",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("{T}: Target creature can't block this turn."),
        ),
    }))
}
