use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_HOLY_NIMBUS;
use mtg_engine_core::ability::{
    Ability, Activator, Instead, ProposedEvent, Restriction, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Knight of the Holy Nimbus: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// If this creature would be destroyed, regenerate it. (Tap it, remove it from combat, and heal all damage on it.)
// {2}: This creature can't be regenerated this turn. Only your opponents may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_HOLY_NIMBUS,
        "Knight of the Holy Nimbus",
        "{W}{W}",
        &["Human", "Rebel", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    // Rules 701.19b-c: a regeneration replacement from a static ability,
    // which "can't be regenerated" stops.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Regenerate,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeRegenerated),
        )
        .activated_by(Activator::Opponents)
        .with_text("{2}: This creature can't be regenerated this turn. Only your opponents may activate this ability."),
    )
}
