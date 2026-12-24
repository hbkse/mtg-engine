use crate::helpers::*;
use crate::ids::BLOOD_CHIN_RAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blood-Chin Rager: Whenever this creature attacks, Warrior creatures you control gain menace until end of turn. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_CHIN_RAGER, "Blood-Chin Rager", "{1}{B}", &["Human", "Warrior"], 2, 2)
    .with_ability(
        Ability::when_attacks(Effect::gain_keyword(
            Objects::Matching(creatures_you_control().subtype("Warrior")),
            Keyword::Menace,
        ))
        .with_text("Whenever this creature attacks, Warrior creatures you control gain menace until end of turn."),
    )
}
