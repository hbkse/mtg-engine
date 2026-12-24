use crate::helpers::*;
use crate::ids::OJI_THE_EXQUISITE_BLADE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oji, the Exquisite Blade: When Oji enters, you gain 2 life and scry 2.
// Whenever you cast your second spell each turn, exile up to one target creature you control, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OJI_THE_EXQUISITE_BLADE, "Oji, the Exquisite Blade", "{2}{W}{U}", &["Human", "Monk"], 2, 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::gain_life(2), Effect::scry(2)]))
                .with_text("When Oji enters, you gain 2 life and scry 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![TargetSpec::object(creatures_you_control()).optional()],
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
            .with_text("Whenever you cast your second spell each turn, exile up to one target creature you control, then return it to the battlefield under its owner's control."),
        )
}
