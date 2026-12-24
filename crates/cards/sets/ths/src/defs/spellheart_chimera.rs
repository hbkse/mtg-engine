use crate::helpers::*;
use crate::ids::SPELLHEART_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spellheart Chimera: Flying, trample
// Spellheart Chimera's power is equal to the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLHEART_CHIMERA,
        "Spellheart Chimera",
        "{1}{U}{R}",
        &["Chimera"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_graveyard().you_own().any_type(&[
                mtg_engine_core::card::CardType::Instant,
                mtg_engine_core::card::CardType::Sorcery,
            ])),
            toughness: mtg_engine_core::effect::Amount::Fixed(3),
        },
    ))
}
