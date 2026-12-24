use crate::ids::LULLMAGES_FAMILIAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::{Blue, Green};
use mtg_engine_core::target::ObjectFilter;

// Lullmage's Familiar: {T}: Add {G} or {U}.
// Whenever you cast a kicked spell, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LULLMAGES_FAMILIAR,
        "Lullmage's Familiar",
        "{1}{G}{U}",
        &["Beast"],
        2,
        4,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you cast a kicked spell, you gain 2 life."),
    )
}
