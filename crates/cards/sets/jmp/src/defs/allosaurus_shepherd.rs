use crate::helpers::*;
use crate::ids::ALLOSAURUS_SHEPHERD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Allosaurus Shepherd: This spell can't be countered.
// Green spells you control can't be countered.
// {4}{G}{G}: Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a Dinosaur in addition to its other creature types.
pub fn card() -> CardDefinition {
    let your_elves = || Objects::Matching(creatures_you_control().subtype("Elf"));
    CardDefinition::creature(ALLOSAURUS_SHEPHERD, "Allosaurus Shepherd", "{G}", &["Elf", "Shaman"], 1, 1)
        // Rule 604.5: works while it's a spell on the stack.
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().color(Color::Green).you_control(),
        )))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{G}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::set_base_power_toughness(
                        your_elves(),
                        Amount::Fixed(5),
                        Amount::Fixed(5),
                        true,
                    ),
                    Effect::until_end_of_turn(
                        your_elves(),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Dinosaur".into()],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{4}{G}{G}: Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a Dinosaur in addition to its other creature types."),
        )
}
