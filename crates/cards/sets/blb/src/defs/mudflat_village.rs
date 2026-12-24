use crate::helpers::*;
use crate::ids::MUDFLAT_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mudflat Village: {T}: Add {C}.
// {T}: Add {B}. Spend this mana only to cast a creature spell.
// {1}{B}, {T}, Sacrifice this land: Return target Bat, Lizard, Rat, or Squirrel card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(MUDFLAT_VILLAGE, "Mudflat Village")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Black]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Bat")
                        .subtype("Lizard")
                        .subtype("Rat")
                        .subtype("Squirrel"),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}{B}, {T}, Sacrifice this land: Return target Bat, Lizard, Rat, or Squirrel card from your graveyard to your hand."),
        )
}
