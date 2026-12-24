use crate::helpers::*;
use crate::ids::TISHANA_VOICE_OF_THUNDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tishana, Voice of Thunder: Tishana's power and toughness are each equal to the number of cards in your hand.
// You have no maximum hand size.
// When Tishana enters, draw a card for each creature you control.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You));
    CardDefinition::creature(
        TISHANA_VOICE_OF_THUNDER,
        "Tishana, Voice of Thunder",
        "{5}{G}{U}",
        &["Merfolk", "Shaman"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(creatures_you_control()),
        })
        .with_text("When Tishana enters, draw a card for each creature you control."),
    )
}
