use crate::helpers::*;
use crate::ids::SPINNING_DARKNESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spinning Darkness: You may exile the top three black cards of your graveyard rather than pay this spell's mana cost.
// Spinning Darkness deals 3 damage to target nonblack creature. You gain 3 life.
pub fn card() -> CardDefinition {
    // Rule 404.2: the top three are those with at most two black cards above them.
    let black = || {
        ObjectFilter::card_in_graveyard()
            .color(Color::Black)
            .you_own()
    };
    CardDefinition::instant(SPINNING_DARKNESS, "Spinning Darkness", "{4}{B}{B}")
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::exile_cards(
                black().amount_for_it_at_least(
                    Amount::Minus(
                        Box::new(Amount::Fixed(2)),
                        Box::new(Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::CardsAboveIt(black()),
                        }),
                    ),
                    0,
                ),
                3,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
                Effect::gain_life(3),
            ]),
        )
}
