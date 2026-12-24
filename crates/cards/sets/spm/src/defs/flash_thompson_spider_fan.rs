use crate::ids::FLASH_THOMPSON_SPIDER_FAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flash Thompson, Spider-Fan: Flash
// When Flash Thompson enters, choose one or both —
// • Heckle — Tap target creature.
// • Hero Worship — Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLASH_THOMPSON_SPIDER_FAN,
        "Flash Thompson, Spider-Fan",
        "{1}{W}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (vec![TargetSpec::creature()], Effect::Tap(Objects::Target(0))),
                (vec![TargetSpec::creature()], Effect::Untap(Objects::Target(0))),
            ],
        )
        .choosing_at_least(1)
        .with_text("When Flash Thompson enters, choose one or both —\n• Heckle — Tap target creature.\n• Hero Worship — Untap target creature."),
    )
}
