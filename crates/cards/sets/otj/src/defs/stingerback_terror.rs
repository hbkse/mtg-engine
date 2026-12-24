use crate::helpers::*;
use crate::ids::STINGERBACK_TERROR;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Stingerback Terror: Flying, trample
// This creature gets -1/-1 for each card in your hand.
// Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    let per_card = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
            -1,
        )
    };
    CardDefinition::creature(
        STINGERBACK_TERROR,
        "Stingerback Terror",
        "{2}{R}{R}",
        &["Scorpion", "Dragon"],
        7,
        7,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_card(),
        toughness: per_card(),
    }))
    .with_ability(Ability::plot("{2}{R}"))
}
