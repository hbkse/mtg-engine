use crate::helpers::*;
use crate::ids::PROCLAMATION_OF_REBIRTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Proclamation of Rebirth: Return up to three target creature cards with mana value 1 or less from your graveyard to the battlefield.
// Forecast — {5}{W}, Reveal this card from your hand: Return target creature card with mana value 1 or less from your graveyard to the battlefield. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    let small = || creature_card_in_your_graveyard().max_mana_value(1);
    CardDefinition::sorcery(PROCLAMATION_OF_REBIRTH, "Proclamation of Rebirth", "{2}{W}")
        .spell(
            vec![TargetSpec::object(small()).any_number().up_to(Amount::Fixed(3))],
            Effect::put_onto_battlefield(Objects::EachTarget),
        )
        .with_ability(Ability::forecast(
            vec![mana("{5}{W}")],
            vec![TargetSpec::object(small())],
            Effect::put_onto_battlefield(Objects::Target(0)),
            "Forecast — {5}{W}, Reveal this card from your hand: Return target creature card with mana value 1 or less from your graveyard to the battlefield. (Activate only during your upkeep and only once each turn.)",
        ))
}
