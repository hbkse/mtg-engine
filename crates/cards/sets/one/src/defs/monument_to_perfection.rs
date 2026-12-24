use crate::helpers::*;
use crate::ids::MONUMENT_TO_PERFECTION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CharacteristicChanges, Condition, Effect, Objects,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Monument to Perfection: {3}, {T}: Search your library for a basic, Sphere, or Locus land card, reveal it, put it into your hand, then shuffle.
// {3}: This artifact becomes a 9/9 Phyrexian Construct artifact creature, loses all abilities, and gains indestructible and toxic 9. Activate only if there are nine or more lands with different names among the basic, Sphere, and Locus lands you control.
pub fn card() -> CardDefinition {
    let basic_sphere_or_locus = |zone: FilterZone| {
        ObjectFilter::in_zone(zone)
            .with_type(CardType::Land)
            .any_of(vec![
                ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Basic),
                ObjectFilter::in_zone(FilterZone::Any).subtype("Sphere"),
                ObjectFilter::in_zone(FilterZone::Any).subtype("Locus"),
            ])
    };
    CardDefinition::artifact(MONUMENT_TO_PERFECTION, "Monument to Perfection", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    basic_sphere_or_locus(FilterZone::Library),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("{3}, {T}: Search your library for a basic, Sphere, or Locus land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            activated(
                vec![mana("{3}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_subtypes: Some(vec!["Phyrexian".to_string(), "Construct".to_string()]),
                        set_base_pt: Some((9, 9)),
                        lose_all_abilities: true,
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Indestructible),
                            Ability::toxic(9),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            basic_sphere_or_locus(FilterZone::Battlefield).you_control(),
                        ),
                        what: Aggregate::DistinctNames,
                    },
                    n: 9,
                }),
            )
            .with_text("{3}: This artifact becomes a 9/9 Phyrexian Construct artifact creature, loses all abilities, and gains indestructible and toxic 9. Activate only if there are nine or more lands with different names among the basic, Sphere, and Locus lands you control."),
        )
}
