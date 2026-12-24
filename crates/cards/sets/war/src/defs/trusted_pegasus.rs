use crate::ids::TRUSTED_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trusted Pegasus: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRUSTED_PEGASUS, "Trusted Pegasus", "{2}{W}", &["Pegasus"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().without_keyword(Flying),
                )],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("Whenever this creature attacks, target attacking creature without flying gains flying until end of turn."),
        )
}
