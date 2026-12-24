use crate::helpers::*;
use crate::ids::MAVINDA_STUDENTS_ADVOCATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mavinda, Students' Advocate: Flying
// {0}: You may cast target instant or sorcery card from your graveyard this turn. If that spell doesn't target a creature you control, it costs {8} more to cast this way. If that spell would be put into your graveyard, exile it instead. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAVINDA_STUDENTS_ADVOCATE,
        "Mavinda, Students' Advocate",
        "{2}{W}",
        &["Bird", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            // Rules 601.2c / 601.2f / 601.3: the {8} is judged with the
            // targets the spell is cast with.
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    extra_generic: 8,
                    extra_generic_unless_targets: Some(ObjectFilter::creature().you_control()),
                    exiled_instead_of_graveyard: true,
                    ..Default::default()
                },
            },
        )
        .activate_only_once_each_turn()
        .with_text("{0}: You may cast target instant or sorcery card from your graveyard this turn. If that spell doesn't target a creature you control, it costs {8} more to cast this way. If that spell would be put into your graveyard, exile it instead. Activate only once each turn."),
    )
}
