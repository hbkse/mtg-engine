use crate::helpers::*;
use crate::ids::DIAOCHAN_ARTFUL_BEAUTY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Diaochan, Artful Beauty: {T}: Destroy target creature of your choice, then destroy target creature of an opponent's choice. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIAOCHAN_ARTFUL_BEAUTY, "Diaochan, Artful Beauty", "{3}{R}", &["Human", "Advisor"], 1, 1).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature(), TargetSpec::creature().of_an_opponents_choice().separate_word()], Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::Destroy(Objects::Target(1))]))).with_text("{T}: Destroy target creature of your choice, then destroy target creature of an opponent's choice. Activate only during your turn, before attackers are declared."))
}
