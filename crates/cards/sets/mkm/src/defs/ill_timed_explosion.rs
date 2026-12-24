use crate::ids::ILL_TIMED_EXPLOSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Ill-Timed Explosion: Draw two cards. Then you may discard two cards. When you do, Ill-Timed Explosion deals X damage to each creature, where X is the greatest mana value among cards discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ILL_TIMED_EXPLOSION, "Ill-Timed Explosion", "{2}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            // "You may discard two cards": only with two to discard (rule
            // 701.9a); the cards discarded are what was paid.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 2 },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 608.2h: the greatest mana value among the cards
                    // discarded this way.
                    Effect::SetX(Amount::Aggregate {
                        over: Objects::named("paid"),
                        what: Aggregate::GreatestManaValue,
                    }),
                    // Rule 603.12: "When you do".
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Each(ObjectFilter::creature()),
                            amount: Amount::X,
                        }),
                    },
                ]))),
                otherwise: None,
            },
        ]),
    )
}
