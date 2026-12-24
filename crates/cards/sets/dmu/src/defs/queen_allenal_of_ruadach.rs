use crate::helpers::*;
use crate::ids::QUEEN_ALLENAL_OF_RUADACH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Queen Allenal of Ruadach: Queen Allenal of Ruadach's power and toughness are each equal to the number of creatures you control.
// If one or more creature tokens would be created under your control, those tokens plus a 1/1 white Soldier creature token are created instead.
pub fn card() -> CardDefinition {
    let creatures = || count(creatures_you_control());
    CardDefinition::creature(
        QUEEN_ALLENAL_OF_RUADACH,
        "Queen Allenal of Ruadach",
        "{G}{W}{W}",
        &["Elf", "Noble"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: creatures(),
            toughness: creatures(),
        },
    ))
    // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: Some(ObjectFilter::creature()),
        },
        instead: Instead::AlsoCreateToken(Box::new(token("dmu", token_ids::SOLDIER_1_1_WHITE))),
    }))
}
