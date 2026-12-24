use crate::helpers::*;
use crate::ids::LIGHTNING_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Lightning Phoenix: Flying, haste
// This creature can't block.
// At the beginning of your end step, if an opponent was dealt 3 or more damage this turn, you may pay {R}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIGHTNING_PHOENIX, "Lightning Phoenix", "{2}{R}", &["Phoenix"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::your_end_step(),
                // All the damage dealt to an opponent this turn, together.
                Some(Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::player_dealt_damage(Who::Opponent, None),
                        window: Window::ThisTurn,
                    },
                    n: 3,
                }),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, if an opponent was dealt 3 or more damage this turn, you may pay {R}. If you do, return this card from your graveyard to the battlefield."),
        )
}
