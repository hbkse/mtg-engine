use crate::helpers::*;
use crate::ids::HIGHLAND_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Highland Berserker: Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHLAND_BERSERKER,
        "Highland Berserker",
        "{1}{R}",
        &["Human", "Berserker", "Ally"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::creature().you_control().subtype("Ally")),
                    Keyword::FirstStrike,
                )),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain first strike until end of turn."),
    )
}
