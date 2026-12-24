use crate::helpers::*;
use crate::ids::BLOOD_SPORT_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Blood-Sport Champion: Kicker {2} (You may pay an additional {2} as you cast this spell.)
// Deathtouch
// When this creature enters, if it was kicked, other creatures you control gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_SPORT_CHAMPION,
        "Blood-Sport Champion",
        "{1}{B}",
        &["Klingon", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{2}"))
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().other()),
                Keyword::Deathtouch,
            ),
        )
        .with_text("When this creature enters, if it was kicked, other creatures you control gain deathtouch until end of turn."),
    )
}
