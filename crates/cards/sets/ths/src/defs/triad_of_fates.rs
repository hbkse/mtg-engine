use crate::helpers::*;
use crate::ids::TRIAD_OF_FATES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triad of Fates: {1}, {T}: Put a fate counter on another target creature.
// {W}, {T}: Exile target creature that has a fate counter on it, then return it to the battlefield under its owner's control.
// {B}, {T}: Exile target creature that has a fate counter on it. Its controller draws two cards.
pub fn card() -> CardDefinition {
    let fated = || ObjectFilter::creature().with_counter(named("fate"));
    CardDefinition::creature(
        TRIAD_OF_FATES,
        "Triad of Fates",
        "{2}{W}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            put_counters(Objects::Target(0), named("fate"), 1),
        )
        .with_text("{1}, {T}: Put a fate counter on another target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(fated())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("{W}, {T}: Exile target creature that has a fate counter on it, then return it to the battlefield under its owner's control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(fated())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("{B}, {T}: Exile target creature that has a fate counter on it. Its controller draws two cards."),
    )
}
