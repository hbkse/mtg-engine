use crate::helpers::*;
use crate::ids::ISARETH_THE_AWAKENER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Isareth the Awakener: Deathtouch
// Whenever Isareth attacks, you may pay {X}. When you do, return target creature card with mana value X from your graveyard to the battlefield with a corpse counter on it. If that creature would leave the battlefield, exile it instead of putting it anywhere else.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISARETH_THE_AWAKENER,
        "Isareth the Awakener",
        "{1}{B}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        creature_card_in_your_graveyard().mana_value_amount(Amount::X),
                    )],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![(CounterKind::Named("corpse".into()), Amount::Fixed(1))],
                        }
                        .named("entered"),
                        // Rule 614.1a, for as long as it stays there.
                        Effect::exile_instead_of_leaving(Objects::named("entered")),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Isareth attacks, you may pay {X}. When you do, return target creature card with mana value X from your graveyard to the battlefield with a corpse counter on it. If that creature would leave the battlefield, exile it instead of putting it anywhere else."),
    )
}
