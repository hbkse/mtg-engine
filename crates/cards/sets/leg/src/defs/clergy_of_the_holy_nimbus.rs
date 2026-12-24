use crate::helpers::*;
use crate::ids::CLERGY_OF_THE_HOLY_NIMBUS;
use mtg_engine_core::ability::{
    Ability, Activator, Instead, ProposedEvent, Restriction, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Clergy of the Holy Nimbus: If this creature would be destroyed, regenerate it.
// {1}: This creature can't be regenerated this turn. Only your opponents may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLERGY_OF_THE_HOLY_NIMBUS,
        "Clergy of the Holy Nimbus",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Regenerate,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeRegenerated),
        )
        .activated_by(Activator::Opponents)
        .with_text("{1}: This creature can't be regenerated this turn. Only your opponents may activate this ability."),
    )
}
