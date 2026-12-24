use crate::ids::SKYSHIP_PLUNDERER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Skyship Plunderer: Flying
// Whenever this creature deals combat damage to a player, for each kind of counter on target permanent or player, give that permanent or player another counter of that kind.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSHIP_PLUNDERER, "Skyship Plunderer", "{1}{U}", &["Human", "Pirate"], 2, 1)
        .with_keywords(&[Flying])
        // Rule 122.6: every kind, a player's (poison, energy) included.
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(ObjectFilter::permanent()),
                    TargetFilter::Player(ControllerFilter::Any),
                ]))],
                Effect::AnotherCounterOfEachKind {
                    target: 0,
                    or_remove: false,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, for each kind of counter on target permanent or player, give that permanent or player another counter of that kind."),
        )
}
