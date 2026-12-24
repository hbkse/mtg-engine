use crate::helpers::*;
use crate::ids::RENATA_CALLED_TO_THE_HUNT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;

// Renata, Called to the Hunt: Renata's power is equal to your devotion to green. (Each {G} in the mana costs of permanents you control counts toward your devotion to green.)
// Each other creature you control enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENATA_CALLED_TO_THE_HUNT,
        "Renata, Called to the Hunt",
        "{2}{G}{G}",
        &["Demigod"],
        0,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Devotion(vec![Color::Green]),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
