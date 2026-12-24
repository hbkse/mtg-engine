use crate::ids::VENGEANT_EARTH;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeant Earth: Target creature or land you control becomes a 4/4 Elemental creature with haste in addition to its other types until end of turn. It must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENGEANT_EARTH, "Vengeant Earth", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Land])
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Haste)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
