use crate::helpers::*;
use crate::ids::STARFIELD_OF_NYX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starfield of Nyx: At the beginning of your upkeep, you may return target enchantment card from your graveyard to the battlefield.
// As long as you control five or more enchantments, each other non-Aura enchantment you control is a creature in addition to its other types and has base power and base toughness each equal to its mana value.
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.3a: base power and toughness computed for each
    // enchantment it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let enchantments_you_control = || {
        ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .you_control()
    };
    CardDefinition::enchantment(STARFIELD_OF_NYX, "Starfield of Nyx", "{4}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, you may return target enchantment card from your graveyard to the battlefield."),
        )
        .with_ability(Ability::as_long_as(
            control_at_least(enchantments_you_control(), 5),
            StaticAbility::SetCharacteristics {
                filter: enchantments_you_control().not_subtype("Aura").other(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mana_value(), mana_value())),
                    ..Default::default()
                },
            },
        ))
}
