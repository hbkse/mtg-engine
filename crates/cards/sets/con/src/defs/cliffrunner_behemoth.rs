use crate::helpers::*;
use crate::ids::CLIFFRUNNER_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Cliffrunner Behemoth: This creature has haste as long as you control a red permanent.
// This creature has lifelink as long as you control a white permanent.
pub fn card() -> CardDefinition {
    let grant = |color: Color, keyword: Keyword| {
        Ability::as_long_as(
            you_control_one(ObjectFilter::permanent().color(color)),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        CLIFFRUNNER_BEHEMOTH,
        "Cliffrunner Behemoth",
        "{3}{G}",
        &["Rhino", "Beast"],
        5,
        3,
    )
    .with_ability(grant(Color::Red, Keyword::Haste))
    .with_ability(grant(Color::White, Keyword::Lifelink))
}
