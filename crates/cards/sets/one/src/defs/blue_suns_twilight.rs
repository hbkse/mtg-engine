use crate::helpers::*;
use crate::ids::BLUE_SUNS_TWILIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blue Sun's Twilight: Gain control of target creature with mana value X or less. If X is 5 or more, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLUE_SUNS_TWILIGHT, "Blue Sun's Twilight", "{X}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                token_copy(Objects::Target(0), Default::default()),
            ),
        ]),
    )
}
