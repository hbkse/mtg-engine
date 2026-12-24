use crate::ids::JADECRAFT_ARTISAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Jadecraft Artisan: When this creature enters, target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADECRAFT_ARTISAN,
        "Jadecraft Artisan",
        "{3}{G}",
        &["Merfolk", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("When this creature enters, target creature gets +2/+2 until end of turn."),
    )
}
