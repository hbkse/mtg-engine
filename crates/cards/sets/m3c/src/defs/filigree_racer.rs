use crate::helpers::*;
use crate::ids::FILIGREE_RACER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Filigree Racer: When this Vehicle enters, you get {E}{E}{E}{E} (four energy counters).
// Whenever this Vehicle attacks, you may pay {E}{E}. When you do, target instant or sorcery card in your graveyard gains jump-start until end of turn. (You may cast that card from your graveyard by discarding a card in addition to paying its other costs. Then exile it.)
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FILIGREE_RACER, "Filigree Racer", "{3}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 4))
                .with_text("When this Vehicle enters, you get {E}{E}{E}{E} (four energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    // Rule 603.12: the target is chosen once it's paid.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                        effect: Box::new(Effect::gain_ability(
                            Objects::Target(0),
                            Ability::jump_start(),
                        )),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever this Vehicle attacks, you may pay {E}{E}. When you do, target instant or sorcery card in your graveyard gains jump-start until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
