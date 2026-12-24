use crate::helpers::*;
use crate::ids::MANTLE_OF_THE_ANCIENTS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mantle of the Ancients: Enchant creature you control
// When this Aura enters, return any number of target Aura and/or Equipment cards from your graveyard to the battlefield attached to enchanted creature.
// Enchanted creature gets +1/+1 for each Aura and Equipment attached to it.
pub fn card() -> CardDefinition {
    let attached = || {
        count(
            ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .attached_to_same_object(),
        )
    };
    CardDefinition::aura(
        MANTLE_OF_THE_ANCIENTS,
        "Mantle of the Ancients",
        "{3}{W}{W}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Aura")
                    .subtype("Equipment"),
            )
            .any_number()],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                // Rule 608.2h: what it's attached to now, or last was.
                attached_to: Some(Objects::Attached),
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this Aura enters, return any number of target Aura and/or Equipment cards from your graveyard to the battlefield attached to enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: attached(),
        toughness: attached(),
    }))
}
