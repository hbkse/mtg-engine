use crate::helpers::*;
use crate::ids::GIANT_ANKHEG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Giant Ankheg: Trample
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Other creatures you control have trample and ward {2}.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(GIANT_ANKHEG, "Giant Ankheg", "{6}{G}{G}", &["Insect"], 8, 8)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::grant(others(), Keyword::Trample))
        .with_ability(have(others(), Ability::ward("{2}", 0)))
}
