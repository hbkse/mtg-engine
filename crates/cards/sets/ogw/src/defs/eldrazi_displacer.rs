use crate::helpers::*;
use crate::ids::ELDRAZI_DISPLACER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eldrazi Displacer: Devoid (This card has no color.)
// {2}{C}: Exile another target creature, then return it to the battlefield tapped under its owner's control. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDRAZI_DISPLACER, "Eldrazi Displacer", "{2}{W}", &["Eldrazi"], 3, 3)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![mana("{2}{C}")],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("{2}{C}: Exile another target creature, then return it to the battlefield tapped under its owner's control. ({C} represents colorless mana.)"),
        )
}
