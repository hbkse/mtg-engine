use crate::helpers::*;
use crate::ids::BLACK_SUNS_TWILIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::TargetSpec;

// Black Sun's Twilight: Up to one target creature gets -X/-X until end of turn. If X is 5 or more, return a creature card with mana value X or less from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLACK_SUNS_TWILIGHT, "Black Sun's Twilight", "{X}{B}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard().max_mana_value_amount(Amount::X),
                    min: 1,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
