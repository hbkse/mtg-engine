use crate::helpers::*;
use crate::ids::DOOMED_NECROMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Doomed Necromancer: {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMED_NECROMANCER,
        "Doomed Necromancer",
        "{2}{B}",
        &["Human", "Cleric", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield."),
    )
}
