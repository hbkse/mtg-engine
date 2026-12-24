use crate::helpers::creatures_you_control;
use crate::ids::RIDDLE_GATE_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Riddle Gate Gargoyle: Flying
// When this creature enters, you get {E}{E}{E} (three energy counters).
// Whenever you attack, you may pay {E}{E}. When you do, target creature you control gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIDDLE_GATE_GARGOYLE, "Riddle Gate Gargoyle", "{W}{U}", &["Gargoyle"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creatures_you_control())],
                        effect: Box::new(Effect::gain_keyword(
                            Objects::Target(0),
                            Keyword::Lifelink,
                        )),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you attack, you may pay {E}{E}. When you do, target creature you control gains lifelink until end of turn."),
        )
}
