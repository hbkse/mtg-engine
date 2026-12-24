use crate::ids::BLASTER_HULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Blaster Hulk: This spell costs {1} less to cast for each {E} (energy counter) you've paid or lost this turn.
// Haste
// Whenever this creature attacks, you get {E}{E}, then you may pay eight {E}. When you do, this creature deals 8 damage divided as you choose among up to eight targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLASTER_HULK,
        "Blaster Hulk",
        "{6}{R}{R}",
        &["Pirate"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::CostsLessBy(Amount::SumEvents {
        event: EventFilter::new(EventKind::CountersRemoved)
            .with(EventPredicate::CountersOnPlayer(Who::You))
            .with(EventPredicate::Counter(CounterKind::energy())),
        window: Window::ThisTurn,
    }))
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::energy(PlayerRef::Controller, 2),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(8),
                    },
                    // Rules 603.12 / 601.2d: targets and division once it's
                    // paid.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target().divided_among_up_to(8, 8)],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::EachTarget,
                            amount: Amount::Listings,
                        }),
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, you get {E}{E}, then you may pay eight {E}. When you do, this creature deals 8 damage divided as you choose among up to eight targets."),
    )
}
