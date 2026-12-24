use crate::ids::BLISTER_BEETLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Blister Beetle: When this creature enters, target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTER_BEETLE,
        "Blister Beetle",
        "{1}{B}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature enters, target creature gets -1/-1 until end of turn."),
    )
}
