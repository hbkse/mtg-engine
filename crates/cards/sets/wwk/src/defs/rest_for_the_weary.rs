use crate::ids::REST_FOR_THE_WEARY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rest for the Weary: Target player gains 4 life.
// Landfall — If you had a land enter the battlefield under your control this turn, that player gains 8 life instead.
pub fn card() -> CardDefinition {
    let gain = |n: i32| Effect::GainLife {
        player: PlayerRef::Target(0),
        amount: Amount::Fixed(n),
    };
    CardDefinition::instant(REST_FOR_THE_WEARY, "Rest for the Weary", "{1}{W}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(
            Condition::happened_this_turn(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
            gain(8),
            gain(4),
        ),
    )
}
