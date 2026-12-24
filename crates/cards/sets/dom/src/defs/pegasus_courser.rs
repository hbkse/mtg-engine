use crate::ids::PEGASUS_COURSER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pegasus Courser: Flying
// Whenever this creature attacks, another target attacking creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEGASUS_COURSER, "Pegasus Courser", "{2}{W}", &["Pegasus"], 1, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().other(),
                )],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("Whenever this creature attacks, another target attacking creature gains flying until end of turn."),
        )
}
