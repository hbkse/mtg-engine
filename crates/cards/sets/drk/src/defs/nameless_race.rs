use crate::helpers::*;
use crate::ids::NAMELESS_RACE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Nameless Race: Trample
// As this creature enters, pay any amount of life. The amount you pay can't be more than the total number of white nontoken permanents your opponents control plus the total number of white cards in their graveyards.
// Nameless Race's power and toughness are each equal to the life paid as it entered.
pub fn card() -> CardDefinition {
    let white = ObjectFilter::in_zone(FilterZone::Any)
        .color(Color::White)
        .any_of(vec![
            ObjectFilter::permanent().token(false).opponent_controls(),
            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
        ]);
    CardDefinition::creature(NAMELESS_RACE, "Nameless Race", "{3}{B}", &[], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::AsEntersPayLife {
            max: count(white),
        }))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::LifePaidAsEntered,
                toughness: Amount::LifePaidAsEntered,
            },
        ))
}
