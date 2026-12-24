use crate::helpers::*;
use crate::ids::WOJEK_HALBERDIERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Wojek Halberdiers: Battalion — Whenever this creature and at least two other creatures attack, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOJEK_HALBERDIERS, "Wojek Halberdiers", "{R}{W}", &["Human", "Soldier"], 3, 2)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::gain_keyword(Objects::This, Keyword::FirstStrike))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gains first strike until end of turn."),
    )
}
