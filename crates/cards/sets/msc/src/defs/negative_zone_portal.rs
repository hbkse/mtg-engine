use crate::helpers::*;
use crate::ids::NEGATIVE_ZONE_PORTAL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Negative Zone Portal: {2}, {T}: Exile target card from an opponent's graveyard. If it's a creature card, draw a card.
// At the beginning of your upkeep, if there are four or more creature cards exiled with this artifact, flip a coin. If you lose the flip, sacrifice this artifact and return a card exiled with it at random to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEGATIVE_ZONE_PORTAL, "Negative Zone Portal", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                )],
                Effect::seq(vec![
                    // Rule 607.2a: exiled "with" it, for the ability below.
                    Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("{2}, {T}: Exile target card from an opponent's graveyard. If it's a creature card, draw a card."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                    ),
                    n: 4,
                },
                vec![],
                Effect::flip_coin(
                    None,
                    Some(Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        // Any card exiled with it, not only a creature card.
                        Effect::ChooseAtRandom {
                            among: Objects::ExiledWithThis,
                            filter: ObjectFilter::card_in_exile(),
                            count: 1,
                        }
                        .named("returned"),
                        Effect::ReturnToHand(Objects::named("returned")),
                    ])),
                ),
            )
            .with_text("At the beginning of your upkeep, if there are four or more creature cards exiled with this artifact, flip a coin. If you lose the flip, sacrifice this artifact and return a card exiled with it at random to its owner's hand."),
        )
}
