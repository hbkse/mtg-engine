use crate::ids::PHYREXIAN_COLOSSUS;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Colossus: This creature doesn't untap during your untap step.
// Pay 8 life: Untap this creature.
// This creature can't be blocked except by three or more creatures.
pub fn card() -> CardDefinition {
    let on_self = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        })
    };
    CardDefinition::creature(
        PHYREXIAN_COLOSSUS,
        "Phyrexian Colossus",
        "{7}",
        &["Phyrexian", "Golem"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_ability(on_self(Restriction::DoesntUntap))
    .with_ability(
        Ability::activated(vec![Cost::PayLife(8)], vec![], Effect::Untap(Objects::This))
            .with_text("Pay 8 life: Untap this creature."),
    )
    .with_ability(on_self(Restriction::MinBlockers(3)))
}
