use crate::helpers::*;
use crate::ids::EMBODIMENT_OF_INSIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Embodiment of Insight: Vigilance
// Land creatures you control have vigilance.
// Landfall — Whenever a land you control enters, you may have target land you control become a 3/3 Elemental creature with haste until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBODIMENT_OF_INSIGHT,
        "Embodiment of Insight",
        "{4}{G}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Land]))
            .you_control(),
        Keyword::Vigilance,
    ))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![land_you_control()],
            Effect::Optional {
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have target land you control become a 3/3 Elemental creature with haste until end of turn. It's still a land."),
    )
}
