use crate::ids::SPECTRAL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spectral Guardian: As long as this creature is untapped, noncreature artifacts have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_GUARDIAN,
        "Spectral Guardian",
        "{2}{W}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
