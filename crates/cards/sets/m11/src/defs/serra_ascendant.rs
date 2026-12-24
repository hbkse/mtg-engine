use crate::ids::SERRA_ASCENDANT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Serra Ascendant: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// As long as you have 30 or more life, this creature gets +5/+5 and has flying.
pub fn card() -> CardDefinition {
    let thirty = || Condition::AmountAtLeast {
        amount: Amount::LifeOf(PlayerRef::Controller),
        n: 30,
    };
    CardDefinition::creature(
        SERRA_ASCENDANT,
        "Serra Ascendant",
        "{W}",
        &["Human", "Monk"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::as_long_as(
        thirty(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(5),
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(Ability::as_long_as(
        thirty(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
