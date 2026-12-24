use crate::helpers::*;
use crate::ids::TEZZERET_THE_SCHEMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Tezzeret the Schemer: +1: Create a colorless artifact token named Etherium Cell with "{T}, Sacrifice this token: Add one mana of any color."
// −2: Target creature gets +X/-X until end of turn, where X is the number of artifacts you control.
// −7: You get an emblem with "At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5."
pub fn card() -> CardDefinition {
    let artifacts = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    CardDefinition::planeswalker(
        TEZZERET_THE_SCHEMER,
        "Tezzeret the Schemer",
        "{2}{U}{B}",
        "Tezzeret",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("aer", token_ids::ETHERIUM_CELL), 1),
        )
        .with_text("+1: Create a colorless artifact token named Etherium Cell with \"{T}, Sacrifice this token: Add one mana of any color.\""),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: artifacts(),
                toughness: Amount::Scaled(Box::new(artifacts()), -1),
            },
        )
        .with_text("−2: Target creature gets +X/-X until end of turn, where X is the number of artifacts you control."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                        vec![TargetSpec::object(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .you_control(),
                        )],
                        Effect::Continuous {
                            what: Objects::Target(0),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                set_base_pt: Some((5, 5)),
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    )
                    .with_text("At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5."),
                ],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5.\""),
    )
}
