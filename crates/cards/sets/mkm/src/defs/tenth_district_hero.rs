use crate::helpers::{creatures_you_control, mana, strings};
use crate::ids::TENTH_DISTRICT_HERO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Tenth District Hero: {1}{W}, Collect evidence 2: This creature becomes a Human Detective with base power and toughness 4/4 and gains vigilance.
// {2}{W}, Collect evidence 4: If this creature is a Detective, it becomes a legendary creature named Mileva, the Stalwart, it has base power and toughness 5/5, and it gains "Other creatures you control have indestructible."
pub fn card() -> CardDefinition {
    CardDefinition::creature(TENTH_DISTRICT_HERO, "Tenth District Hero", "{1}{W}", &["Human"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::collect_evidence(2)],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(strings(&["Human", "Detective"])),
                        set_base_pt: Some((4, 4)),
                        add_abilities: vec![Ability::Keyword(Keyword::Vigilance)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{1}{W}, Collect evidence 2: This creature becomes a Human Detective with base power and toughness 4/4 and gains vigilance."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}"), Cost::collect_evidence(4)],
                vec![],
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().subtype("Detective"),
                    },
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_supertypes: vec![Supertype::Legendary],
                            set_name: Some("Mileva, the Stalwart".to_string()),
                            set_base_pt: Some((5, 5)),
                            add_abilities: vec![Ability::grant(
                                creatures_you_control().other(),
                                Keyword::Indestructible,
                            )],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ),
            )
            .with_text("{2}{W}, Collect evidence 4: If this creature is a Detective, it becomes a legendary creature named Mileva, the Stalwart, it has base power and toughness 5/5, and it gains \"Other creatures you control have indestructible.\""),
        )
}
