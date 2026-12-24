use crate::helpers::*;
use crate::ids::LORD_OF_EXTINCTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Lord of Extinction: Lord of Extinction's power and toughness are each equal to the number of cards in all graveyards.
pub fn card() -> CardDefinition {
    let cards = || count(ObjectFilter::card_in_graveyard());
    CardDefinition::creature(
        LORD_OF_EXTINCTION,
        "Lord of Extinction",
        "{3}{B}{G}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: cards(),
            toughness: cards(),
        },
    ))
}
