use crate::ids::KNICKKNACK_OUPHE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Knickknack Ouphe: This creature enters with X +1/+1 counters on it.
// When this creature enters, reveal the top X cards of your library. You may put any number of Aura cards with mana value X or less from among them onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KNICKKNACK_OUPHE, "Knickknack Ouphe", "{X}{G}", &["Ouphe"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::reveal_top(Amount::X),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library()
                        .subtype("Aura")
                        .max_mana_value_amount(Amount::X)
                        // Ruling: one with nothing it can enchant can't be
                        // chosen (303.4g).
                        .could_enter_battlefield(ControllerFilter::You),
                    min: 0,
                    max: 999,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]))
            .with_text("When this creature enters, reveal the top X cards of your library. You may put any number of Aura cards with mana value X or less from among them onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a random order."),
        )
}
