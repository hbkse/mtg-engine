use crate::helpers::*;
use crate::ids::ENIGMA_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};

// Enigma Drake: Flying. Enigma Drake's power is equal to the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENIGMA_DRAKE, "Enigma Drake", "{1}{U}{R}", &["Drake"], 0, 4)
        .star_pt(true, false)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::Matching(instant_or_sorcery_in_graveyard()),
                    what: Aggregate::Count,
                },
                toughness: Amount::Fixed(4),
            },
        ))
}
