use crate::helpers::*;
use crate::ids::SYR_CARAH_THE_BOLD;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Syr Carah, the Bold: Whenever Syr Carah or an instant or sorcery spell you control deals damage to a player, exile the top card of your library. You may play that card this turn.
// {T}: Syr Carah deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYR_CARAH_THE_BOLD,
        "Syr Carah, the Bold",
        "{3}{R}{R}",
        &["Human", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::attached_self(),
                    instant_or_sorcery_spell().you_control(),
                ]),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Whenever Syr Carah or an instant or sorcery spell you control deals damage to a player, exile the top card of your library. You may play that card this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: Syr Carah deals 1 damage to any target."),
    )
}
