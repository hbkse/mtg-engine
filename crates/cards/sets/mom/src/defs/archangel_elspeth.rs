use crate::helpers::*;
use crate::ids::ARCHANGEL_ELSPETH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Archangel Elspeth: +1: Create a 1/1 white Soldier creature token with lifelink.
// −2: Put two +1/+1 counters on target creature. It becomes an Angel in addition to its other types and gains flying.
// −6: Return all nonland permanent cards with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ARCHANGEL_ELSPETH,
        "Archangel Elspeth",
        "{2}{W}{W}",
        "Elspeth",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("mom", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1),
        )
        .with_text("+1: Create a 1/1 white Soldier creature token with lifelink."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one(Objects::Target(0), 2),
                // Rule 205.1b: in addition to its other types, with no
                // duration.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Angel".to_string()],
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("−2: Put two +1/+1 counters on target creature. It becomes an Angel in addition to its other types and gains flying."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    nonland_permanent_card_in_your_graveyard().max_mana_value(3),
                ),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("−6: Return all nonland permanent cards with mana value 3 or less from your graveyard to the battlefield."),
    )
}
