use crate::ids::COSMIC_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Keyword, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Cosmic Spider-Man: Flying, first strike, trample, lifelink, haste
// At the beginning of combat on your turn, other Spiders you control gain flying, first strike, trample, lifelink, and haste until end of turn.
pub fn card() -> CardDefinition {
    let keywords: [Keyword; 5] = [Flying, FirstStrike, Trample, Lifelink, Haste];
    let spiders = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .you_control()
                .subtype("Spider")
                .other(),
        )
    };
    CardDefinition::creature(
        COSMIC_SPIDER_MAN,
        "Cosmic Spider-Man",
        "{W}{U}{B}{R}{G}",
        &["Spider", "Human", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&keywords)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(
                keywords
                    .iter()
                    .map(|k| Effect::gain_keyword(spiders(), *k))
                    .collect(),
            ),
        )
        .with_text("At the beginning of combat on your turn, other Spiders you control gain flying, first strike, trample, lifelink, and haste until end of turn."),
    )
}
