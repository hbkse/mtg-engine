use crate::helpers::{all_colors, strings, tap_mana_ability};
use crate::ids::GALLIFREY_COUNCIL_CHAMBER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Gallifrey Council Chamber: When Gallifrey Council Chamber enters, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Time Lord or Alien spell or activate an ability of a Time Lord or Alien.
pub fn card() -> CardDefinition {
    let time_lord_or_alien =
        |zone: ObjectFilter| zone.with(Predicate::Subtype(strings(&["Time Lord", "Alien"])));
    CardDefinition::land(GALLIFREY_COUNCIL_CHAMBER, "Gallifrey Council Chamber")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::surveil(1))
                .with_text("When Gallifrey Council Chamber enters, surveil 1."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        // Rule 106.6; 109.2: "a Time Lord" is a permanent.
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(time_lord_or_alien(ObjectFilter::spell())),
                abilities_of: Some(time_lord_or_alien(ObjectFilter::permanent())),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
