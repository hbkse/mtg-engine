use crate::ids::CHASM_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chasm Drake: Flying
// Whenever this creature attacks, target creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHASM_DRAKE, "Chasm Drake", "{4}{U}", &["Drake"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("Whenever this creature attacks, target creature you control gains flying until end of turn."),
        )
}
