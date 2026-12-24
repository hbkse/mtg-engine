use crate::ids::SYLVAN_AWAKENING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Sylvan Awakening: Until your next turn, all lands you control become 2/2 Elemental creatures with reach, indestructible, and haste. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYLVAN_AWAKENING, "Sylvan Awakening", "{2}{G}").spell(
        vec![],
        // Rule 611.2c: the lands you control as it resolves.
        Effect::UntilYourNextTurn(Box::new(Effect::Continuous {
            what: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Elemental".to_string()],
                set_base_pt: Some((2, 2)),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Reach),
                    Ability::Keyword(Keyword::Indestructible),
                    Ability::Keyword(Keyword::Haste),
                ],
                ..Default::default()
            }),
            until_end_of_turn: true,
        })),
    )
}
