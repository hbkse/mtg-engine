use crate::ids::FRODO_BAGGINS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Frodo Baggins: Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you.
// As long as Frodo Baggins is your Ring-bearer, it must be blocked if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRODO_BAGGINS,
        "Frodo Baggins",
        "{G}{W}",
        &["Halfling", "Scout"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().supertype(Supertype::Legendary),
            ])),
            vec![],
            Effect::ring_tempts_you(),
        )
        .with_text("Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you."),
    )
    // Rule 701.54e: a Ring-bearer is its controller's.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self().ring_bearer(true),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
}
