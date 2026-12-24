use crate::helpers::*;
use crate::ids::SUTINA_SPEAKER_OF_THE_TAJURU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sutina, Speaker of the Tajuru: When Sutina enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Whenever Sutina attacks, you may return a land you control to its owner's hand. When you do, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUTINA_SPEAKER_OF_THE_TAJURU,
        "Sutina, Speaker of the Tajuru",
        "{2}{G}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("When Sutina enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::return_to_hand(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                then: Some(Box::new(
                    // Rule 603.12: a reflexive trigger, its targets chosen as it triggers.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(plus_counter(0)),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever Sutina attacks, you may return a land you control to its owner's hand. When you do, put a +1/+1 counter on target creature."),
    )
}
