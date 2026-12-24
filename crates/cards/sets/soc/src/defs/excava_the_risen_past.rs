use crate::ids::EXCAVA_THE_RISEN_PAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Excava, the Risen Past: Flying, haste
// Whenever Excava attacks, return up to one target artifact, creature, or non-Aura enchantment card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it. It's a 1/1 Spirit creature with flying in addition to its other types. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        EXCAVA_THE_RISEN_PAST,
        "Excava, the Risen Past",
        "{2}{R}{W}",
        &["Spirit", "Horse"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .max_mana_value(3)
                        .any_of(vec![
                            any().any_type(&[CardType::Artifact, CardType::Creature]),
                            any().with_type(CardType::Enchantment).not_subtype("Aura"),
                        ]),
                )
                .optional(),
            ],
            Effect::seq(vec![
                // Rule 611.2e: it's a 1/1 Spirit creature as it enters.
                Effect::EntersWith {
                    what: Objects::Target(0),
                    changes: CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Spirit".to_string()],
                        set_base_pt: Some((1, 1)),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("Whenever Excava attacks, return up to one target artifact, creature, or non-Aura enchantment card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it. It's a 1/1 Spirit creature with flying in addition to its other types."),
    )
}
