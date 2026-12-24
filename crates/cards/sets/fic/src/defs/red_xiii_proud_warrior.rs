use crate::helpers::*;
use crate::ids::RED_XIII_PROUD_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Red XIII, Proud Warrior: Vigilance, trample
// Other modified creatures you control have vigilance and trample. (Equipment, Auras you control, and counters are modifications.)
// Cosmo Memory — When Red XIII enters, return target Aura or Equipment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other().modified(true);
    CardDefinition::creature(RED_XIII_PROUD_WARRIOR, "Red XIII, Proud Warrior", "{1}{R}{G}", &["Beast", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(Ability::grant(others(), Keyword::Vigilance))
        .with_ability(Ability::grant(others(), Keyword::Trample))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Aura")
                        .subtype("Equipment"),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Cosmo Memory — When Red XIII enters, return target Aura or Equipment card from your graveyard to your hand."),
        )
}
