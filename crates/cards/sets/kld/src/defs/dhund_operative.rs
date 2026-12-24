use crate::helpers::*;
use crate::ids::DHUND_OPERATIVE;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Dhund Operative: As long as you control an artifact, this creature gets +1/+0 and has deathtouch.
pub fn card() -> CardDefinition {
    let artifact = || control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1);
    CardDefinition::creature(
        DHUND_OPERATIVE,
        "Dhund Operative",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        artifact(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        artifact(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
