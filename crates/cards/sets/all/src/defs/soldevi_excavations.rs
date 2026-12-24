use crate::helpers::*;
use crate::ids::SOLDEVI_EXCAVATIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Soldevi Excavations: If this land would enter, sacrifice an untapped Island instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add {C}{U}.
// {1}, {T}: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::land(SOLDEVI_EXCAVATIONS, "Soldevi Excavations")
        .with_ability(Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent().subtype("Island").tapped(false),
            1,
        ))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Blue,
            ])),
        ))
        .with_ability(
            Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::scry(1))
                .with_text("{1}, {T}: Scry 1."),
        )
}
