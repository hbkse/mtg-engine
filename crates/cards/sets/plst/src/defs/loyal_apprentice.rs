use crate::helpers::*;
use crate::ids::LOYAL_APPRENTICE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Loyal Apprentice: Haste
// Lieutenant — At the beginning of combat on your turn, if you control your commander, create a 1/1 colorless Thopter artifact creature token with flying. That token gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_APPRENTICE, "Loyal Apprentice", "{1}{R}", &["Human", "Artificer"], 2, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                you_control_your_commander(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("c18", token_ids::THOPTER_1_1_COLORLESS), 1)
                        .named("created"),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                ]),
            )
            .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, create a 1/1 colorless Thopter artifact creature token with flying. That token gains haste until end of turn."),
        )
}
