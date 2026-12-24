use crate::helpers::*;
use crate::ids::BRAVE_THE_WILDS;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Brave the Wilds: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// If this spell was bargained, target land you control becomes a 3/3 Elemental creature with haste that's still a land.
// Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRAVE_THE_WILDS, "Brave the Wilds", "{G}")
        .with_ability(Ability::bargain())
        .spell(
            // Rule 702.166d: the target is chosen only if it's bargained.
            vec![land_you_control().if_bargained()],
            Effect::seq(vec![
                Effect::when(
                    Condition::bargained(),
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![Ability::Keyword(Haste)],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ),
                search_basic_lands(1, CardDestination::Hand),
            ]),
        )
}
