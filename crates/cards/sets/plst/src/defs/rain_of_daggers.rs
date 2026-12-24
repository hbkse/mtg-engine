use crate::ids::RAIN_OF_DAGGERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rain of Daggers: Destroy all creatures target opponent controls. You lose 2 life for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAIN_OF_DAGGERS, "Rain of Daggers", "{4}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            ))
            .named("destroyed"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("destroyed")), 2),
            },
        ]),
    )
}
