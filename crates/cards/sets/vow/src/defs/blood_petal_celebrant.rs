use crate::helpers::*;
use crate::ids::BLOOD_PETAL_CELEBRANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blood Petal Celebrant: This creature has first strike as long as it's attacking.
// When this creature dies, create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_PETAL_CELEBRANT,
        "Blood Petal Celebrant",
        "{1}{R}",
        &["Vampire"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("vow", token_ids::BLOOD), 1))
            .with_text("When this creature dies, create a Blood token."),
    )
}
