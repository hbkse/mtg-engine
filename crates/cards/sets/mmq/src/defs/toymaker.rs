use crate::helpers::*;
use crate::ids::TOYMAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Toymaker: {1}, {T}, Discard a card: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn. (It retains its abilities.)
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.2d: base power and toughness computed for the
    // artifact it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(TOYMAKER, "Toymaker", "{2}", &["Spellshaper"], 1, 1)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(Artifact)
                        .not_type(Creature),
                )],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Creature],
                        set_base_pt_amounts: Some((mana_value(), mana_value())),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}, {T}, Discard a card: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn. (It retains its abilities.)"),
        )
}
