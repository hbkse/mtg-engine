use crate::helpers::*;
use crate::ids::WILFRED_MOTT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;

// Wilfred Mott: Look to the Stars — At the beginning of your upkeep, put a time counter on Wilfred Mott. Then look at the top X cards of your library, where X is the number of time counters on Wilfred Mott. You may put a nonland permanent card with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILFRED_MOTT, "Wilfred Mott", "{3}{W}", &["Human", "Soldier"], 2, 4)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::time(), 1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    // Rule 608.2h: as it last existed, if it left.
                    from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::time()),
                    }),
                    filter: permanent_card(FilterZone::Library)
                        .not_type(CardType::Land)
                        .max_mana_value(3),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("Look to the Stars — At the beginning of your upkeep, put a time counter on Wilfred Mott. Then look at the top X cards of your library, where X is the number of time counters on Wilfred Mott. You may put a nonland permanent card with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    )
}
