use crate::ids::URBAN_DAGGERTOOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Urban Daggertooth: Vigilance
// Enrage — Whenever this creature is dealt damage, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBAN_DAGGERTOOTH,
        "Urban Daggertooth",
        "{2}{G}{G}",
        &["Dinosaur"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Enrage — Whenever this creature is dealt damage, proliferate."),
    )
}
