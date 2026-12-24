use crate::ids::GRAND_ABOLISHER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Grand Abolisher: During your turn, your opponents can't cast spells or
// activate abilities of artifacts, creatures, or enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAND_ABOLISHER,
        "Grand Abolisher",
        "{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::cant_be_activated(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Enchantment,
        ]))
        .only_by(Who::Opponent),
    ))
}
