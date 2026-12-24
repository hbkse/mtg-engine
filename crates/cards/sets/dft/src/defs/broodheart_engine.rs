use crate::helpers::*;
use crate::ids::BROODHEART_ENGINE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Broodheart Engine: At the beginning of your upkeep, surveil 1.
// {2}{B}{G}, {T}, Sacrifice this artifact: Return target creature or Vehicle card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BROODHEART_ENGINE, "Broodheart Engine", "{B}{G}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
                .with_text("At the beginning of your upkeep, surveil 1."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{B}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    creature_or_vehicle_card(FilterZone::Graveyard).you_own(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("{2}{B}{G}, {T}, Sacrifice this artifact: Return target creature or Vehicle card from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
