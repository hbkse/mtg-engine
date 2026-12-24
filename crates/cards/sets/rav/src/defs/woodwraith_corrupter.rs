use crate::helpers::*;
use crate::ids::WOODWRAITH_CORRUPTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Woodwraith Corrupter: {1}{B}{G}, {T}: Target Forest becomes a 4/4 black and green Elemental Horror creature. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODWRAITH_CORRUPTER,
        "Woodwraith Corrupter",
        "{3}{B}{B}{G}",
        &["Elemental", "Horror"],
        3,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{G}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Forest"))],
            // No duration (rule 611.2a): it stays a creature.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into(), "Horror".into()],
                    set_colors: Some(vec![Color::Black, Color::Green]),
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{1}{B}{G}, {T}: Target Forest becomes a 4/4 black and green Elemental Horror creature. It's still a land."),
    )
}
