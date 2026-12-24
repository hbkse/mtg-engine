use crate::ids::DESERTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CounteredDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Desertion: Counter target spell. If an artifact or creature spell is countered this way, put that card onto the battlefield under your control instead of into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESERTION, "Desertion", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::CounterInstead {
            target: 0,
            spells: ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
            to: CounteredDestination::BattlefieldUnderYourControl,
        },
    )
}
