use crate::helpers::*;
use crate::ids::PUCAS_COVENANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Puca's Covenant: Whenever a creature you control with a counter on it dies, you may return another target permanent card with mana value less than or equal to the number of counters on that creature from your graveyard to your hand. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PUCAS_COVENANT, "Puca's Covenant", "{2}{G}").with_ability(
        Ability::triggered(
            // Rule 603.10a: judged as it last existed.
            Trigger::dies(creatures_you_control().with_any_counter()),
            vec![TargetSpec::object(
                permanent_card(FilterZone::graveyard())
                    .you_own()
                    .max_mana_value_amount(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::TotalCounters,
                    })
                    .other_than(Objects::Triggering),
            )],
            // Rule 603.2h: used up for the turn only if it's done.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::ReturnToHand(Objects::Target(0)),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever a creature you control with a counter on it dies, you may return another target permanent card with mana value less than or equal to the number of counters on that creature from your graveyard to your hand. Do this only once each turn."),
    )
}
