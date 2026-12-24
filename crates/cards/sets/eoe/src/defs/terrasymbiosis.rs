use crate::ids::TERRASYMBIOSIS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Terrasymbiosis: Whenever you put one or more +1/+1 counters on a creature you control, you may draw that many cards. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TERRASYMBIOSIS, "Terrasymbiosis", "{2}{G}").with_ability(
        // Rule 603.2h: once it has drawn this turn, it doesn't trigger again.
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::creature().you_control(),
                CounterKind::PlusOnePlusOne,
                Who::You,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you put one or more +1/+1 counters on a creature you control, you may draw that many cards. Do this only once each turn."),
    )
}
