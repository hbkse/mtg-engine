use crate::helpers::*;
use crate::ids::KAGEMARO_FIRST_TO_SUFFER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Kagemaro, First to Suffer: Kagemaro's power and toughness are each equal to the number of cards in your hand.
// {B}, Sacrifice Kagemaro: All creatures get -X/-X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(cards_in_your_hand()), -1);
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You));
    CardDefinition::creature(KAGEMARO_FIRST_TO_SUFFER, "Kagemaro, First to Suffer", "{3}{B}{B}", &["Demon", "Spirit"], 0, 0)
.legendary().star_pt(true, true)
.with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
.with_ability(Ability::activated(vec![mana("{B}"), Cost::SacrificeThis], vec![], Effect::Pump { what: Objects::Matching(ObjectFilter::creature()), power: x(), toughness: x() }).with_text("{B}, Sacrifice Kagemaro: All creatures get -X/-X until end of turn, where X is the number of cards in your hand."))
}
