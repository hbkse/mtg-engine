use crate::helpers::*;
use crate::ids::PAIR_O_DICE_LOST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Pair o' Dice Lost: Roll two six-sided dice. Return any number of cards with total mana value X or less from your graveyard to your hand, where X is the total of those results. Exile Pair o' Dice Lost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PAIR_O_DICE_LOST, "Pair o' Dice Lost", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_dice(Amount::Fixed(2), 6).named("total"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard().you_own(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![Together::TotalManaValueAtMost(Amount::named("total"))],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
