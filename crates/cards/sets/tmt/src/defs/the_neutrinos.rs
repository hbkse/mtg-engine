use crate::helpers::*;
use crate::ids::THE_NEUTRINOS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Neutrinos: Flying
// Alliance — Whenever another creature you control enters, The Neutrinos get +1/+0 until end of turn.
// Whenever The Neutrinos attack, exile up to one target creature you own, then return it to the battlefield under your control tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_NEUTRINOS,
        "The Neutrinos",
        "{2}{R}{W}",
        &["Elf", "Rebel"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Keyword(Keyword::Flying))
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(1, 0))
            .with_text("Alliance — Whenever another creature you control enters, The Neutrinos get +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().you_own()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }.named("entered"),
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("Whenever The Neutrinos attack, exile up to one target creature you own, then return it to the battlefield under your control tapped and attacking."),
    )
}
