use crate::helpers::*;
use crate::ids::OTHERWORLDLY_JOURNEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Otherworldly Journey: Exile target creature. At the beginning of the next end step, return that card to the battlefield under its owner's control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OTHERWORLDLY_JOURNEY, "Otherworldly Journey", "{1}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                }),
            ]),
        )
}
