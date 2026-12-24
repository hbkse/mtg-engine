use crate::helpers::*;
use crate::ids::DARING_SKYJEK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Daring Skyjek: Battalion — Whenever this creature and at least two other creatures attack, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARING_SKYJEK, "Daring Skyjek", "{1}{W}", &["Human", "Knight"], 3, 1)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::gain_keyword(Objects::This, Keyword::Flying))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gains flying until end of turn."),
    )
}
