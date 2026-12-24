use crate::ids::WORD_OF_UNDOING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Word of Undoing: Return target creature and all white Auras you own attached to it to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORD_OF_UNDOING, "Word of Undoing", "{U}").spell(
        // Rule 608.2c: all at once.
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .color(Color::White)
                    .you_own()
                    .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
            ]))),
    )
}
