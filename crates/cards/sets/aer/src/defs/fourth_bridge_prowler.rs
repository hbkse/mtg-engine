use crate::ids::FOURTH_BRIDGE_PROWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fourth Bridge Prowler: When this creature enters, you may have target creature get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOURTH_BRIDGE_PROWLER,
        "Fourth Bridge Prowler",
        "{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, -1, -1)),
            },
        )
        .with_text(
            "When this creature enters, you may have target creature get -1/-1 until end of turn.",
        ),
    )
}
