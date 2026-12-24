use crate::ids::TRAINED_CONDOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trained Condor: Flying
// Whenever this creature attacks, another target creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAINED_CONDOR, "Trained Condor", "{2}{U}", &["Bird"], 2, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().you_control().other()],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("Whenever this creature attacks, another target creature you control gains flying until end of turn."),
        )
}
