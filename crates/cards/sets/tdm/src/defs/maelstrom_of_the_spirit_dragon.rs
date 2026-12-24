use crate::helpers::*;
use crate::ids::MAELSTROM_OF_THE_SPIRIT_DRAGON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Maelstrom of the Spirit Dragon: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Dragon spell or an Omen spell.
// {4}, {T}, Sacrifice this land: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(MAELSTROM_OF_THE_SPIRIT_DRAGON, "Maelstrom of the Spirit Dragon")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .with(Predicate::Subtype(vec!["Dragon".into(), "Omen".into()])),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().subtype("Dragon"),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            )
            .with_text("{4}, {T}, Sacrifice this land: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle."),
        )
}
