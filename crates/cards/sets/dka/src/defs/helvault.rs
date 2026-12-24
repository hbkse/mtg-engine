use crate::helpers::*;
use crate::ids::HELVAULT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helvault: {1}, {T}: Exile target creature you control.
// {7}, {T}: Exile target creature you don't control.
// When Helvault is put into a graveyard from the battlefield, return all cards exiled with it to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HELVAULT, "Helvault", "{3}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Exile target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{7}, {T}: Exile target creature you don't control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::ExiledWithThis,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("When Helvault is put into a graveyard from the battlefield, return all cards exiled with it to the battlefield under their owners' control."),
        )
}
