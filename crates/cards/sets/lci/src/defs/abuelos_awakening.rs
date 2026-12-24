use crate::ids::ABUELOS_AWAKENING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Abuelo's Awakening: Return target artifact or non-Aura enchantment card from your graveyard to the battlefield with X additional +1/+1 counters on it. It's a 1/1 Spirit creature with flying in addition to its other types.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(ABUELOS_AWAKENING, "Abuelo's Awakening", "{X}{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_control().any_of(vec![
                any().with_type(CardType::Artifact),
                any().with_type(CardType::Enchantment).not_subtype("Aura"),
            ]),
        )],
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
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::X)],
                under: None,
                attached_to: None,
            },
        ]),
    )
}
