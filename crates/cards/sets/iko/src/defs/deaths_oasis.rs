use crate::helpers::*;
use crate::ids::DEATHS_OASIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Death's Oasis: Whenever a nontoken creature you control dies, mill two cards. Then return a creature card with lesser mana value than the creature that died from your graveyard to your hand.
// {1}, Sacrifice this enchantment: You gain life equal to the greatest mana value among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATHS_OASIS, "Death's Oasis", "{W}{B}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: creature_card_in_your_graveyard().max_mana_value_amount(Amount::Minus(
                            Box::new(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                            Box::new(Amount::Fixed(1)),
                        )),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("Whenever a nontoken creature you control dies, mill two cards. Then return a creature card with lesser mana value than the creature that died from your graveyard to your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestManaValue,
                    },
                },
            )
            .with_text("{1}, Sacrifice this enchantment: You gain life equal to the greatest mana value among creatures you control."),
        )
}
