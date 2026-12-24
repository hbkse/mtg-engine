use crate::ids::UNCTUSS_RETROFITTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unctus's Retrofitter: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature enters, up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNCTUSS_RETROFITTER,
        "Unctus's Retrofitter",
        "{2}{U}",
        &["Phyrexian", "Artificer"],
        2,
        3,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )
            .optional()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 for as long as this creature remains on the battlefield."),
    )
}
