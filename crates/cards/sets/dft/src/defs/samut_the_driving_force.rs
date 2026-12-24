use crate::helpers::*;
use crate::ids::SAMUT_THE_DRIVING_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};

// Samut, the Driving Force: First strike, vigilance, haste
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Other creatures you control get +X/+0, where X is your speed.
// Noncreature spells you cast cost {X} less to cast, where X is your speed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMUT_THE_DRIVING_FORCE,
        "Samut, the Driving Force",
        "{3}{R}{G}{W}",
        &["Human", "Warrior", "Cleric"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Haste])
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Speed(PlayerRef::Controller),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: noncreature_spell(),
        amount: Amount::Speed(PlayerRef::Controller),
    }))
}
