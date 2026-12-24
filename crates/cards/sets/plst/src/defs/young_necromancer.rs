use crate::helpers::*;
use crate::ids::YOUNG_NECROMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Young Necromancer: When this creature enters, you may exile two cards from your graveyard. When you do, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOUNG_NECROMANCER, "Young Necromancer", "{4}{B}", &["Human", "Warlock"], 2, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost("{0}"),
                    count: 2,
                },
                // Rule 603.12: "when you do".
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
                })),
                otherwise: None,
            })
            .with_text("When this creature enters, you may exile two cards from your graveyard. When you do, return target creature card from your graveyard to the battlefield."),
        )
}
