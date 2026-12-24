use crate::ids::TRITON_WAVEBREAKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Triton Wavebreaker: Bestow {1}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// As long as this permanent is a creature, it has prowess. (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Enchanted creature gets +1/+1 and has prowess.
pub fn card() -> CardDefinition {
    let has_prowess = |filter| StaticAbility::GrantAbility {
        filter,
        ability: Box::new(Ability::prowess()),
    };
    CardDefinition::creature(
        TRITON_WAVEBREAKER,
        "Triton Wavebreaker",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{1}{U}")
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature(),
        },
        has_prowess(ObjectFilter::attached_self()),
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(has_prowess(ObjectFilter::attached())))
}
