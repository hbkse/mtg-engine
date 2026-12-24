use crate::helpers::*;
use crate::ids::GOHAM_DJINN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Goham Djinn: {1}{B}: Regenerate this creature.
// This creature gets -2/-2 as long as black is the most common color among all permanents or is tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOHAM_DJINN, "Goham Djinn", "{5}{B}", &["Djinn"], 5, 5)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{B}: Regenerate this creature."),
        )
        .with_ability(Ability::as_long_as(
            most_common_color(Color::Black),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ))
}
