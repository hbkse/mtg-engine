use crate::helpers::*;
use crate::ids::JOLRAEL_EMPRESS_OF_BEASTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jolrael, Empress of Beasts: {2}{G}, {T}, Discard two cards: All lands target player controls become 3/3 creatures until end of turn. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLRAEL_EMPRESS_OF_BEASTS,
        "Jolrael, Empress of Beasts",
        "{3}{G}{G}",
        &["Human", "Spellshaper"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                Cost::discard_cards(ObjectFilter::card_in_hand().you_own(), 2, vec![]),
            ],
            vec![TargetSpec::player()],
            // Rule 611.2c: the lands are those the player controls as it resolves.
            Effect::Continuous {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_target(0),
                ),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{2}{G}, {T}, Discard two cards: All lands target player controls become 3/3 creatures until end of turn. They're still lands."),
    )
}
