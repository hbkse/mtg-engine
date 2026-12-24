use crate::ids::BLACK_WIDOW_DOUBLE_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Black Widow, Double Agent: Deathtouch
// Whenever a creature you control attacks alone, it gains first strike and menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_DOUBLE_AGENT,
        "Black Widow, Double Agent",
        "{1}{W}{B}",
        &["Human", "Hero", "Villain"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Triggering, Keyword::FirstStrike),
                Effect::gain_keyword(Objects::Triggering, Keyword::Menace),
            ]),
        )
        .with_text("Whenever a creature you control attacks alone, it gains first strike and menace until end of turn."),
    )
}
