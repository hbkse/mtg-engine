use crate::helpers::*;
use crate::ids::DRAGONLORD_ATARKA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragonlord Atarka: Flying, trample
// When Dragonlord Atarka enters, it deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGONLORD_ATARKA, "Dragonlord Atarka", "{5}{R}{G}", &["Elder", "Dragon"], 8, 8)
    .legendary().with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker().opponent_controls()).divided(5)],
            Effect::DealDamage { from: Objects::This, to: DamageTo::EachTarget, amount: Amount::Listings },
        )
        .with_text("When Dragonlord Atarka enters, it deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control."),
    )
}
