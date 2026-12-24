use crate::helpers::*;
use crate::ids::KROVIKAN_MIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Krovikan Mist: Flying
// Krovikan Mist's power and toughness are each equal to the number of Illusions on the battlefield.
pub fn card() -> CardDefinition {
    let illusions = || count(ObjectFilter::permanent().subtype("Illusion"));
    CardDefinition::creature(
        KROVIKAN_MIST,
        "Krovikan Mist",
        "{1}{U}",
        &["Illusion"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: illusions(),
            toughness: illusions(),
        },
    ))
}
