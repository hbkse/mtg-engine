use crate::helpers::*;
use crate::ids::GHOST_VACUUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghost Vacuum: {T}: Exile target card from a graveyard.
// {6}, {T}, Sacrifice this artifact: Put each creature card exiled with this artifact onto the battlefield under your control with a flying counter on it. Each of them is a 1/1 Spirit in addition to its other types. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let exiled_creatures = || {
        Objects::Matching(
            ObjectFilter::card_in_exile()
                .exiled_with_source()
                .with_type(CardType::Creature),
        )
    };
    CardDefinition::artifact(GHOST_VACUUM, "Ghost Vacuum", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().for_any_player())],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{T}: Exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2e: they are 1/1 Spirits as they enter.
                    Effect::EntersWith {
                        what: exiled_creatures(),
                        changes: CharacteristicChanges {
                            add_subtypes: strings(&["Spirit"]),
                            set_base_pt: Some((1, 1)),
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: exiled_creatures(),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![(CounterKind::Named("flying".to_string()), Amount::Fixed(1))],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("{6}, {T}, Sacrifice this artifact: Put each creature card exiled with this artifact onto the battlefield under your control with a flying counter on it. Each of them is a 1/1 Spirit in addition to its other types. Activate only as a sorcery."),
        )
}
