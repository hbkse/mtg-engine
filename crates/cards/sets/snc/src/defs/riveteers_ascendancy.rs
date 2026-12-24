use crate::helpers::*;
use crate::ids::RIVETEERS_ASCENDANCY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Riveteers Ascendancy: Whenever you sacrifice a creature, you may return target creature card with lesser mana value from your graveyard to the battlefield tapped. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIVETEERS_ASCENDANCY, "Riveteers Ascendancy", "{B}{R}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(creatures_you_control()),
                // Rule 603.3d.
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value_amount(Amount::Minus(
                        Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        Box::new(Amount::Fixed(1)),
                    )),
                )],
                // Rule 603.2h: used up for the turn only if it's done.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        },
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever you sacrifice a creature, you may return target creature card with lesser mana value from your graveyard to the battlefield tapped. Do this only once each turn."),
        )
}
