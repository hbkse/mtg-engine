use crate::helpers::*;
use crate::ids::PLAGUE_RATS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Plague Rats: Plague Rats's power and toughness are each equal to the number of creatures named Plague Rats on the battlefield.
pub fn card() -> CardDefinition {
    let rats = || count(ObjectFilter::creature().named("Plague Rats"));
    CardDefinition::creature(PLAGUE_RATS, "Plague Rats", "{2}{B}", &["Rat"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: rats(),
                toughness: rats(),
            },
        ))
}
