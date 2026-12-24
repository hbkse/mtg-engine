use crate::ids::VAMPIRE_ENVOY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vampire Envoy: Flying
// Whenever this creature becomes tapped, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_ENVOY,
        "Vampire Envoy",
        "{2}{B}",
        &["Vampire", "Cleric", "Ally"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature becomes tapped, you gain 1 life."),
    )
}
