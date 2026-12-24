use crate::ids::STENSIA_INNKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stensia Innkeeper: When this creature enters, tap target land an opponent controls. That land doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STENSIA_INNKEEPER,
        "Stensia Innkeeper",
        "{3}{R}",
        &["Vampire"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("When this creature enters, tap target land an opponent controls. That land doesn't untap during its controller's next untap step."),
    )
}
