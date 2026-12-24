use crate::ids::THE_LADY_OF_OTARIA;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Lady of Otaria: You may tap three untapped Dwarves you control rather than pay this spell's mana cost.
// At the beginning of each end step, if a land you controlled was put into a graveyard from the battlefield this turn, reveal the top four cards of your library. You may put any number of Dwarf cards from among them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_LADY_OF_OTARIA, "The Lady of Otaria", "{3}{R}{G}", &["Avatar"], 5, 5)
        .legendary()
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::tap_matching(
                ObjectFilter::permanent().subtype("Dwarf").you_control(),
                3,
            )],
            spend_only_mana_from: None,
        })
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(EventFilter::dies(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
                vec![],
                Effect::seq(vec![
                    Effect::reveal_top(Amount::Fixed(4)),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(4),
                        filter: ObjectFilter::card_in_library().subtype("Dwarf"),
                        min: 0,
                        max: u32::MAX,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    },
                ]),
            )
            .with_text("At the beginning of each end step, if a land you controlled was put into a graveyard from the battlefield this turn, reveal the top four cards of your library. You may put any number of Dwarf cards from among them into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
