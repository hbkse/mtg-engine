use crate::helpers::*;
use crate::ids::WOLVERINE_CLAWS_OUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wolverine, Claws Out: You may have Wolverine assign his combat damage as though he weren't blocked.
// Whenever a Mutant you control attacks, double its power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLVERINE_CLAWS_OUT,
        "Wolverine, Claws Out",
        "{3}{G}",
        &["Mutant", "Berserker", "Hero"],
        2,
        5,
    )
    .legendary()
    .with_ability(assigns_damage_as_though_unblocked())
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().subtype("Mutant").you_control()),
            vec![],
            Effect::double_power(Objects::Triggering),
        )
        .with_text("Whenever a Mutant you control attacks, double its power until end of turn."),
    )
}
