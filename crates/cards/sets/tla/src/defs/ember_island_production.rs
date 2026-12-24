use crate::helpers::creatures_you_control;
use crate::ids::EMBER_ISLAND_PRODUCTION;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ember Island Production: Choose one —
// • Create a token that's a copy of target creature you control, except it's not legendary and it's a 4/4 Hero in addition to its other types.
// • Create a token that's a copy of target creature an opponent controls, except it's not legendary and it's a 2/2 Coward in addition to its other types.
pub fn card() -> CardDefinition {
    let copy = |pt: (i32, i32), subtype: &str| Effect::CreateTokenCopies {
        attached_to: None,
        of: Objects::Target(0),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        tapped: false,
        except: CopyExceptions {
            not_legendary: true,
            power_toughness: Some(pt),
            add_subtypes: vec![subtype.to_string()],
            ..Default::default()
        },
    };
    CardDefinition::sorcery(
        EMBER_ISLAND_PRODUCTION,
        "Ember Island Production",
        "{3}{U}{U}",
    )
    .modal(vec![
        (
            vec![TargetSpec::object(creatures_you_control())],
            copy((4, 4), "Hero"),
        ),
        (
            vec![TargetSpec::creature().opponent_controls()],
            copy((2, 2), "Coward"),
        ),
    ])
}
