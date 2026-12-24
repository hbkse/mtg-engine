use crate::helpers::*;
use crate::ids::FLAMEWAKE_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Flamewake Phoenix: Flying, haste. This creature attacks each combat if able. Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or greater, you may pay {R}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEWAKE_PHOENIX,
        "Flamewake Phoenix",
        "{1}{R}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::triggered_from_graveyard(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        Some(ferocious()),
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
    ).with_text("Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or greater, you may pay {R}. If you do, return this card from your graveyard to the battlefield."))
}
