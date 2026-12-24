use crate::helpers::*;
use crate::ids::PHOENIX_CHICK;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phoenix Chick: Flying, haste
// This creature can't block.
// Whenever you attack with three or more creatures, you may pay {R}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHOENIX_CHICK, "Phoenix Chick", "{R}", &["Phoenix"], 1, 1)
        .with_keywords(&[Flying, Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        // Rule 113.6k: it works from the graveyard.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::attack(Who::You, 3),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::This,
                            owner_controls: true,
                            tapped: true,
                            counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                            under: None,
                            attached_to: None,
                        }.named("entered"),
                        Effect::PutIntoCombatAttacking(Objects::named("entered")),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you attack with three or more creatures, you may pay {R}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking with a +1/+1 counter on it."),
        )
}
