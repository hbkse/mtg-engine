use crate::helpers::*;
use crate::ids::DISTINGUISHED_CONJURER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Distinguished Conjurer: Whenever another creature you control enters, you gain 1 life.
// {4}{W}, {T}: Exile another target creature you control, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISTINGUISHED_CONJURER, "Distinguished Conjurer", "{1}{W}", &["Human", "Wizard"], 1, 2)
        .with_ability(
            Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
                .with_text("Whenever another creature you control enters, you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("{4}{W}, {T}: Exile another target creature you control, then return it to the battlefield under its owner's control."),
        )
}
