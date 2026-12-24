use crate::helpers::*;
use crate::ids::KNIGHT_OF_DAWN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knight of Dawn: First strike
// {W}{W}: This creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_DAWN,
        "Knight of Dawn",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::This,
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("{W}{W}: This creature gains protection from the color of your choice until end of turn."),
    )
}
