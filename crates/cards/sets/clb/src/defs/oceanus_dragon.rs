use crate::ids::OCEANUS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Oceanus Dragon: Flying
// When this creature enters, tap target creature an opponent controls. Goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OCEANUS_DRAGON, "Oceanus Dragon", "{4}{U}{U}", &["Dragon"], 3, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::goad(Objects::Target(0)),
                ]),
            )
            .with_text("When this creature enters, tap target creature an opponent controls. Goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"),
        )
}
