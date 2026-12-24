use crate::helpers::*;
use crate::ids::COLD_STORAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cold Storage: {3}: Exile target creature you control.
// Sacrifice this artifact: Return each creature card exiled with this artifact to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLD_STORAGE, "Cold Storage", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{3}: Exile target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .exiled_with_source()
                            .with_type(CardType::Creature),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("Sacrifice this artifact: Return each creature card exiled with this artifact to the battlefield under your control."),
        )
}
