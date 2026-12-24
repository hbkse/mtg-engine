use crate::helpers::*;
use crate::ids::BOG_BADGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Bog Badger: Kicker {B} (You may pay an additional {B} as you cast this spell.)
// When this creature enters, if it was kicked, creatures you control gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_BADGER, "Bog Badger", "{2}{G}", &["Badger"], 3, 3)
        .with_ability(Ability::kicker("{B}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
            )
            .with_text("When this creature enters, if it was kicked, creatures you control gain menace until end of turn."),
        )
}
