use crate::helpers::*;
use crate::ids::DAXOS_BLESSED_BY_THE_SUN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;

// Daxos, Blessed by the Sun: Daxos's toughness is equal to your devotion to white.
// Whenever another creature you control enters or dies, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAXOS_BLESSED_BY_THE_SUN,
        "Daxos, Blessed by the Sun",
        "{W}{W}",
        &["Demigod"],
        2,
        0,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .star_pt(false, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: Amount::Devotion(vec![Color::White]),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::enters(creatures_you_control().other()),
                Trigger::dies(creatures_you_control().other()),
            ]),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature you control enters or dies, you gain 1 life."),
    )
}
