use crate::helpers::*;
use crate::ids::PHANTOM_NANTUKO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Phantom Nantuko: Trample
// This creature enters with two +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
// {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_NANTUKO,
        "Phantom Nantuko",
        "{2}{G}",
        &["Insect", "Spirit"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(2)))
    .with_ability(phantom_prevention())
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{T}: Put a +1/+1 counter on this creature."),
    )
}
