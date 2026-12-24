use crate::helpers::*;
use crate::ids::HUNTING_KAVU;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Hunting Kavu: {1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTING_KAVU, "Hunting Kavu", "{1}{R}{G}", &["Kavu"], 2, 3).with_ability(
        Ability::activated(
            vec![mana("{1}{R}{G}"), mtg_engine_core::ability::Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .without_keyword(Keyword::Flying)
                    .attacking_player(ControllerFilter::You),
            )],
            // Both at once.
            Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().with(Predicate::IsTarget(0)),
            ]))),
        )
        .with_text("{1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you."),
    )
}
