use crate::helpers::*;
use crate::ids::JANDOR_FORTUNED_TRAVELER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jandor, Fortuned Traveler: Each Beast, Camel, Horse, Elephant, and Wolf creature you control is a Mount in addition to its other types and has saddle 2. (Tap any number of other creatures you control with total power 2 or more: That Mount becomes saddled until end of turn. Saddle only as a sorcery.)
// Whenever a saddled creature you control attacks, it gets +2/+2 until end of turn. Draw a card. Create a Food token.
pub fn card() -> CardDefinition {
    let steeds = || {
        creatures_you_control().any_of(
            ["Beast", "Camel", "Horse", "Elephant", "Wolf"]
                .map(|t| ObjectFilter::creature().subtype(t))
                .to_vec(),
        )
    };
    CardDefinition::creature(
        JANDOR_FORTUNED_TRAVELER,
        "Jandor, Fortuned Traveler",
        "{1}{R}{G}{W}",
        &["Human", "Citizen"],
        2,
        4,
    )
    .legendary()
    // Rules 205.3m, 613.1d, 613.1f.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: steeds(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Mount".into()],
            ..Default::default()
        },
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: steeds(),
        ability: Box::new(Ability::saddle(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::pump(Objects::Triggering, 2, 2),
                Effect::draw(1),
                create_food(),
            ]),
        )
        .with_text("Whenever a saddled creature you control attacks, it gets +2/+2 until end of turn. Draw a card. Create a Food token."),
    )
}
