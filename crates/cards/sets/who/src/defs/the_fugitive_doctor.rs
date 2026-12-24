use crate::helpers::*;
use crate::ids::THE_FUGITIVE_DOCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Fugitive Doctor: When The Fugitive Doctor enters, investigate.
// Whenever The Fugitive Doctor attacks, you may sacrifice a Clue. When you do, target instant or sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_FUGITIVE_DOCTOR, "The Fugitive Doctor", "{3}{R}{G}", &["Time Lord", "Doctor"], 4, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::investigate())
                .with_text("When The Fugitive Doctor enters, investigate."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Clue").you_control(),
                },
                // Rule 603.12: "when you do".
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                    effect: Box::new(Effect::gain_ability(
                        Objects::Target(0),
                        Ability::flashback("{2}{R}{G}"),
                    )),
                })),
                otherwise: None,
            })
            .with_text("Whenever The Fugitive Doctor attacks, you may sacrifice a Clue. When you do, target instant or sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn."),
        )
}
