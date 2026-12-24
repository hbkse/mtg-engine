use crate::helpers::*;
use crate::ids::ZORALINE_COSMOS_CALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zoraline, Cosmos Caller: Flying, vigilance
// Whenever a Bat you control attacks, you gain 1 life.
// Whenever Zoraline enters or attacks, you may pay {W}{B} and 2 life. When you do, return target nonland permanent card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZORALINE_COSMOS_CALLER,
        "Zoraline, Cosmos Caller",
        "{1}{W}{B}",
        &["Bat", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().subtype("Bat").you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a Bat you control attacks, you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}{B}"),
                    life: 2,
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // goes on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        nonland_permanent_card_in_your_graveyard().max_mana_value(3),
                    )],
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Zoraline enters or attacks, you may pay {W}{B} and 2 life. When you do, return target nonland permanent card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it."),
    )
}
