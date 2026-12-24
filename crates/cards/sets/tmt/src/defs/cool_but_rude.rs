use crate::ids::COOL_BUT_RUDE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Cool but Rude: (Gain the next level as a sorcery to add its ability.)
// Whenever you attack, you may discard a card. If you do, draw a card.
// {1}{R}: Level 2
// Whenever you discard a card, this Class deals 2 damage to each opponent.
// {1}{R}: Level 3
// When this Class becomes level 3, search your library for a card, put it into your hand, shuffle, then discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::class(COOL_BUT_RUDE, "Cool but Rude", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you attack, you may discard a card. If you do, draw a card."),
        )
        .class_level(
            2,
            "{1}{R}",
            vec![
                Ability::triggered(
                    Trigger::discards(Who::You),
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(2),
                    },
                )
                .with_text("Whenever you discard a card, this Class deals 2 damage to each opponent."),
            ],
        )
        .class_level(
            3,
            "{1}{R}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(3),
                    vec![],
                    Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Library,
                            filter: ObjectFilter::card_in_library(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::ShuffleLibrary,
                            together: vec![],
                        },
                        Effect::DiscardAtRandom {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(1),
                        },
                    ]),
                )
                .with_text("When this Class becomes level 3, search your library for a card, put it into your hand, shuffle, then discard a card at random."),
            ],
        )
}
