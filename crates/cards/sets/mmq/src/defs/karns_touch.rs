use crate::ids::KARNS_TOUCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karn's Touch: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn. (It retains its abilities.)
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.2d: base power and toughness follow its mana value.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::instant(KARNS_TOUCH, "Karn's Touch", "{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
        )],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((mana_value(), mana_value())),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    )
}
