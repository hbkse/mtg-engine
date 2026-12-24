use crate::helpers::*;
use crate::ids::ORDRUUN_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Ordruun Veteran: Battalion — Whenever this creature and at least two other creatures attack, this creature gains double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORDRUUN_VETERAN, "Ordruun Veteran", "{2}{R}{W}", &["Minotaur", "Soldier"], 3, 1)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::gain_keyword(Objects::This, Keyword::DoubleStrike))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gains double strike until end of turn."),
    )
}
