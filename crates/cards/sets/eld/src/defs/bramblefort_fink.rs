use crate::helpers::*;
use crate::ids::BRAMBLEFORT_FINK;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bramblefort Fink: {8}: This creature has base power and toughness 10/10 until end of turn. Activate only if you control an Oko planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLEFORT_FINK,
        "Bramblefort Fink",
        "{1}{G}",
        &["Ouphe"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Oko"),
            )),
            ..ActivatedAbility::new(
                vec![mana("{8}")],
                vec![],
                Effect::set_base_power_toughness(
                    Objects::This,
                    Amount::Fixed(10),
                    Amount::Fixed(10),
                    true,
                ),
            )
        })
        .with_text("{8}: This creature has base power and toughness 10/10 until end of turn. Activate only if you control an Oko planeswalker."),
    )
}
