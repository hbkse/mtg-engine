use crate::helpers::*;
use crate::ids::MARKER_BEETLES;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Marker Beetles: When this creature dies, target creature gets +1/+1 until end of turn.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKER_BEETLES,
        "Marker Beetles",
        "{1}{G}{G}",
        &["Insect"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 1, 1),
        )
        .with_text("When this creature dies, target creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
