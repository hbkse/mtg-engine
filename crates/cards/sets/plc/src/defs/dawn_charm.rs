use crate::ids::DAWN_CHARM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Dawn Charm: Choose one —
// • Prevent all combat damage that would be dealt this turn.
// • Regenerate target creature.
// • Counter target spell that targets you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAWN_CHARM, "Dawn Charm", "{1}{W}").modal(vec![
        (
            vec![],
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().targeting_player(ControllerFilter::You),
            )],
            Effect::counter(0),
        ),
    ])
}
