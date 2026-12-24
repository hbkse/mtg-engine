use crate::helpers::*;
use crate::ids::SEJIRI_MERFOLK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sejiri Merfolk: As long as you control a Plains, this creature has first strike and lifelink. (Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    let plains = || you_control_one(ObjectFilter::permanent().subtype("Plains"));
    let grant = |keyword: Keyword| {
        Ability::as_long_as(
            plains(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        SEJIRI_MERFOLK,
        "Sejiri Merfolk",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        2,
        1,
    )
    .with_ability(grant(Keyword::FirstStrike))
    .with_ability(grant(Keyword::Lifelink))
}
