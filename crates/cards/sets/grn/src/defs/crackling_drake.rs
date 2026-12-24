use crate::helpers::*;
use crate::ids::CRACKLING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Crackling Drake: Flying
// Crackling Drake's power is equal to the total number of instant and sorcery cards you own in exile and in your graveyard.
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRACKLING_DRAKE,
        "Crackling Drake",
        "{U}{U}{R}{R}",
        &["Drake"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_keywords(&[Flying])
    // Rule 604.3: a characteristic-defining ability, working in all zones.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: izzet_spell_cards_you_own(),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
