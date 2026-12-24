use crate::helpers::*;
use crate::ids::TURTLE_LAIR;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Turtle Lair: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Ninja or Turtle spell.
// {3}, {T}: Target Ninja or Turtle can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(TURTLE_LAIR, "Turtle Lair")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Ninja").subtype("Turtle")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Ninja").subtype("Turtle"),
                )],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{3}, {T}: Target Ninja or Turtle can't be blocked this turn."),
        )
}
