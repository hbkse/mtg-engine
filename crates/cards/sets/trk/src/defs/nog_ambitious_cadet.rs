use crate::helpers::*;
use crate::ids::NOG_AMBITIOUS_CADET;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Nog, Ambitious Cadet: Menace
// {1}: If Nog is a Rogue, he becomes a Ferengi Scout with base power and toughness 3/4 and gains "Whenever Nog becomes tapped, surveil 2."
// {3}: If Nog is a Scout, he becomes a Ferengi Officer and gains "You may play lands from your graveyard" and "You may play an additional land on each of your turns."
pub fn card() -> CardDefinition {
    let is = |subtype: &str| Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().subtype(subtype),
    };
    CardDefinition::creature(
        NOG_AMBITIOUS_CADET,
        "Nog, Ambitious Cadet",
        "{B}{G}",
        &["Ferengi", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::when(
                is("Rogue"),
                // Rules 613.1d, 205.1a: a permanent effect; his creature
                // types are replaced.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Ferengi".into(), "Scout".into()]),
                        set_base_pt: Some((3, 4)),
                        add_abilities: vec![Ability::triggered(
                            Trigger::becomes_tapped(ObjectFilter::attached_self()),
                            vec![],
                            Effect::surveil(2),
                        )
                        .with_text("Whenever Nog becomes tapped, surveil 2.")],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ),
        )
        .with_text("{1}: If Nog is a Rogue, he becomes a Ferengi Scout with base power and toughness 3/4 and gains \"Whenever Nog becomes tapped, surveil 2.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::when(
                is("Scout"),
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Ferengi".into(), "Officer".into()]),
                        add_abilities: vec![
                            Ability::Static(StaticAbility::MayPlay {
                                exiled_instead_of_graveyard: false,
                                filter: ObjectFilter::card_in_graveyard()
                                    .you_control()
                                    .with_type(CardType::Land),
                                cast_only: false,
                                free: false,
                                once_per_type: false,
                                condition: None,
                                additional_costs: vec![],
                                life_for_mana_value: false,
                            }),
                            Ability::Static(StaticAbility::AdditionalLand),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ),
        )
        .with_text("{3}: If Nog is a Scout, he becomes a Ferengi Officer and gains \"You may play lands from your graveyard\" and \"You may play an additional land on each of your turns.\""),
    )
}
