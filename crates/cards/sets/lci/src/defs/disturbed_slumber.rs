use crate::ids::DISTURBED_SLUMBER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disturbed Slumber: Until end of turn, target land you control becomes a 4/4 Dinosaur creature with reach and haste. It's still a land. It must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISTURBED_SLUMBER, "Disturbed Slumber", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Dinosaur".into()],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Reach),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    ..Default::default()
                }),
            ),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
