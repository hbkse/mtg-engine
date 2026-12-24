use crate::helpers::*;
use crate::ids::SERUM_CORE_CHIMERA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serum-Core Chimera: Flying
// Whenever you cast a noncreature spell, put an oil counter on this creature.
// Remove three oil counters from this creature: Draw a card. Then you may discard a nonland card. When you discard a card this way, this creature deals 3 damage to target creature or planeswalker. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERUM_CORE_CHIMERA,
        "Serum-Core Chimera",
        "{2}{U}{R}",
        &["Phyrexian", "Chimera"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(
        activated(
            vec![Cost::RemoveCounters {
                counter: oil(),
                count: 3,
            }],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::DiscardMatching {
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_or_planeswalker())],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(3),
                        }),
                    })),
                    otherwise: None,
                },
            ]),
            true,
            false,
            None,
        )
        .with_text("Remove three oil counters from this creature: Draw a card. Then you may discard a nonland card. When you discard a card this way, this creature deals 3 damage to target creature or planeswalker. Activate only as a sorcery."),
    )
}
