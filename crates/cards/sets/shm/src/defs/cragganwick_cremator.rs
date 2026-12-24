use crate::ids::CRAGGANWICK_CREMATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Cragganwick Cremator: When this creature enters, discard a card at random. If you discard a creature card this way, this creature deals damage equal to that card's power to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAGGANWICK_CREMATOR,
        "Cragganwick Cremator",
        "{2}{R}{R}",
        &["Giant", "Shaman"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("discarded"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::named("discarded"),
                            what: Quantity::Power,
                        },
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, discard a card at random. If you discard a creature card this way, this creature deals damage equal to that card's power to target player or planeswalker."),
    )
}
