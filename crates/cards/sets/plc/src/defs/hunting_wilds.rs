use crate::ids::HUNTING_WILDS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Hunting Wilds: Kicker {3}{G} (You may pay an additional {3}{G} as you cast this spell.)
// Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle.
// If this spell was kicked, untap all Forests put onto the battlefield this way. They become 3/3 green creatures with haste that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNTING_WILDS, "Hunting Wilds", "{3}{G}")
        .with_ability(Ability::kicker("{3}{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Forest"),
                    2,
                    CardDestination::BattlefieldTapped,
                )
                .named("found"),
                // Rule 611.2a: no duration, so they stay creatures.
                Effect::when(
                    Condition::Kicked,
                    Effect::seq(vec![
                        Effect::Untap(Objects::named("found")),
                        Effect::Continuous {
                            what: Objects::named("found"),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                set_colors: Some(vec![Color::Green]),
                                set_base_pt: Some((3, 3)),
                                add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ]),
                ),
            ]),
        )
}
