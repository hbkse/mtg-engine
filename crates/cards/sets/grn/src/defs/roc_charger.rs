use crate::ids::ROC_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roc Charger: Flying
// Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROC_CHARGER, "Roc Charger", "{2}{W}", &["Bird"], 1, 3)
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
