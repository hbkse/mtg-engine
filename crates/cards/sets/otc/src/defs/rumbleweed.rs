use crate::helpers::*;
use crate::ids::RUMBLEWEED;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rumbleweed: This spell costs {1} less to cast for each land card in your graveyard.
// Reach, vigilance, trample
// When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(
        RUMBLEWEED,
        "Rumbleweed",
        "{10}{G}",
        &["Plant", "Elemental"],
        8,
        8,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(ObjectFilter::card_in_graveyard().with_type(Land).you_own()),
        condition: None,
    })
    .with_keywords(&[Reach, Vigilance, Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Pump {
                what: others(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
            Effect::gain_keyword(others(), Trample),
        ]))
        .with_text("When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn."),
    )
}
