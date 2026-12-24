use crate::ids::BRILLIANCE_UNLEASHED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Brilliance Unleashed: Choose one or both —
// • Brilliance Unleashed deals 5 damage to target creature.
// • Choose target artifact card in your graveyard. Return it to the battlefield if it's an artifact creature card. Otherwise, return it to the battlefield and it's a 3/3 Robot artifact creature with flying.
pub fn card() -> CardDefinition {
    let put_back = Effect::PutOntoBattlefield {
        what: Objects::Target(0),
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    CardDefinition::sorcery(BRILLIANCE_UNLEASHED, "Brilliance Unleashed", "{4}{U}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::damage(5, 0)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .with_type(CardType::Artifact),
                    )],
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Artifact)
                                .with(Predicate::Type(vec![CardType::Creature])),
                        },
                        put_back.clone(),
                        // Rule 611.2e: it's a 3/3 Robot artifact creature with
                        // flying as it enters; 205.1b: it keeps its other
                        // types and subtypes.
                        Effect::seq(vec![
                            Effect::EntersWith {
                                what: Objects::Target(0),
                                changes: CharacteristicChanges {
                                    add_types: vec![CardType::Artifact, CardType::Creature],
                                    set_subtypes: Some(vec!["Robot".into()]),
                                    set_base_pt: Some((3, 3)),
                                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                                    ..Default::default()
                                },
                            },
                            put_back,
                        ]),
                    ),
                ),
            ],
        )
        .choosing_at_least(1)
}
