use crate::helpers::*;
use crate::ids::MAGNIVORE;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Sorcery};
use mtg_engine_core::target::ObjectFilter;

// Magnivore: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Magnivore's power and toughness are each equal to the number of sorcery cards in all graveyards.
pub fn card() -> CardDefinition {
    let sorceries = || count(ObjectFilter::card_in_graveyard().with_type(Sorcery));
    CardDefinition::creature(MAGNIVORE, "Magnivore", "{2}{R}{R}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Haste])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: sorceries(),
                toughness: sorceries(),
            },
        ))
}
