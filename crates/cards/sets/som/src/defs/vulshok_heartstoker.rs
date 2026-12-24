use crate::ids::VULSHOK_HEARTSTOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vulshok Heartstoker: When this creature enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_HEARTSTOKER,
        "Vulshok Heartstoker",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters, target creature gets +2/+0 until end of turn."),
    )
}
