use crate::helpers::*;
use crate::ids::DOSE_OF_DAWNGLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Dose of Dawnglow: Return target creature card from your graveyard to the battlefield. Then if it isn't your main phase, blight 2. (Put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    let your_main_phase = Condition::All(vec![
        Condition::YourTurn,
        Condition::Any(vec![
            Condition::DuringStep(Step::PrecombatMain),
            Condition::DuringStep(Step::PostcombatMain),
        ]),
    ]);
    CardDefinition::instant(DOSE_OF_DAWNGLOW, "Dose of Dawnglow", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::when(Condition::Not(Box::new(your_main_phase)), Effect::blight(2)),
        ]),
    )
}
