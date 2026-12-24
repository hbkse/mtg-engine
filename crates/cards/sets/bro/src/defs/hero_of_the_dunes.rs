use crate::helpers::*;
use crate::ids::HERO_OF_THE_DUNES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hero of the Dunes: When this creature enters, return target artifact or creature card with mana value 3 or less from your graveyard to the battlefield.
// Creatures you control with mana value 3 or less get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_THE_DUNES,
        "Hero of the Dunes",
        "{3}{W}{B}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Creature])
                    .max_mana_value(3),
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
        .with_text("When this creature enters, return target artifact or creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().max_mana_value(3),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
}
