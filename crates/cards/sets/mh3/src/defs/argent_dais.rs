use crate::helpers::*;
use crate::ids::ARGENT_DAIS;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Argent Dais: This artifact enters with two oil counters on it.
// Whenever two or more creatures attack, put an oil counter on this artifact.
// {2}, {T}, Remove two oil counters from this artifact: Exile another target nonland permanent. Its controller draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARGENT_DAIS, "Argent Dais", "{1}{W}")
        .with_ability(enters_with_oil(2))
        .with_ability(
            // Any player's attack (ruling).
            Ability::triggered(
                Trigger::attack(Who::Any, 2),
                vec![],
                put_counters(Objects::This, oil(), 1),
            )
            .with_text("Whenever two or more creatures attack, put an oil counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 2,
                    },
                ],
                vec![TargetSpec::object(nonland_permanent().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfTarget(0),
                        count: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("{2}, {T}, Remove two oil counters from this artifact: Exile another target nonland permanent. Its controller draws two cards."),
        )
}
