use crate::ids::RELIVE_THE_PAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relive the Past: Return up to one target artifact card, up to one target land card, and up to one target non-Aura enchantment card from your graveyard to the battlefield. They are 5/5 Elemental creatures in addition to their other types.
pub fn card() -> CardDefinition {
    let from_graveyard = |t: CardType| {
        TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(t).you_own()).optional()
    };
    CardDefinition::sorcery(RELIVE_THE_PAST, "Relive the Past", "{5}{G}{W}").spell(
        vec![
            from_graveyard(CardType::Artifact),
            from_graveyard(CardType::Land).separate_word(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .not_subtype("Aura")
                    .you_own(),
            )
            .optional()
            .separate_word(),
        ],
        Effect::seq(vec![
            // Rule 611.2e: they're 5/5 Elemental creatures as they enter.
            Effect::EntersWith {
                what: Objects::EachTarget,
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
