use crate::helpers::*;
use crate::ids::ARCHPRIEST_OF_IONA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Archpriest of Iona: Archpriest of Iona's power is equal to the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// At the beginning of combat on your turn, if you have a full party, target creature gets +1/+1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHPRIEST_OF_IONA,
        "Archpriest of Iona",
        "{W}",
        &["Human", "Cleric"],
        0,
        2,
    )
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: party_size(),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            full_party(),
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 1, Keyword::Flying),
        )
        .with_text("At the beginning of combat on your turn, if you have a full party, target creature gets +1/+1 and gains flying until end of turn."),
    )
}
