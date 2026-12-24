use crate::helpers::*;
use crate::ids::MABEL_BITTER_RECLUSE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mabel, Bitter Recluse: Deathtouch When Mabel enters, remove up to three counters from another target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MABEL_BITTER_RECLUSE,
        "Mabel, Bitter Recluse",
        "{B}",
        &["Mouse", "Warlock"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker().other())],
            Effect::remove_up_to_counters(Objects::Target(0), 3),
        )
        .with_text("When Mabel enters, remove up to three counters from another target creature or planeswalker."),
    )
}
