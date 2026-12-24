use crate::helpers::*;
use crate::ids::THRENODY_SINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Threnody Singer: Flash
// Flying
// When this creature enters, target creature an opponent controls gets -X/-0 until end of turn, where X is your devotion to blue.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRENODY_SINGER,
        "Threnody Singer",
        "{1}{U}",
        &["Siren"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::Devotion(vec![Color::Blue])), -1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("When this creature enters, target creature an opponent controls gets -X/-0 until end of turn, where X is your devotion to blue."),
    )
}
