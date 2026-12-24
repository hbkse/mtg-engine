use crate::ids::JUVENILE_MIST_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Juvenile Mist Dragon: Flying
// Confounding Clouds — When this creature enters, for each opponent, tap up to one target creature that player controls. Each of those creatures doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUVENILE_MIST_DRAGON, "Juvenile Mist Dragon", "{3}{U}{U}", &["Dragon"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Two players: up to one creature of the one opponent.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls().optional()],
                Effect::seq(vec![
                    Effect::Tap(Objects::EachTarget),
                    Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
                ]),
            )
            .with_text("Confounding Clouds — When this creature enters, for each opponent, tap up to one target creature that player controls. Each of those creatures doesn't untap during its controller's next untap step."),
        )
}
