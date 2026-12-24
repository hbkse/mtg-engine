use crate::helpers::*;
use crate::ids::THE_FIRST_TYRANNIC_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The First Tyrannic War: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You may put a creature card from your hand onto the battlefield. If its mana cost contains {X}, it enters with a number of +1/+1 counters on it equal to the number of lands you control.
// II, III — Double the number of each kind of counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_FIRST_TYRANNIC_WAR, "The First Tyrannic War", "{2}{G}{U}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand().you_own().with_type(CardType::Creature),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    // Rule 614.12: the mana cost it would have on the
                    // battlefield, a copied one's if it enters as a copy.
                    Effect::EntersWithCounters {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::permanent().x_in_mana_cost(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                    },
                    Effect::put_onto_battlefield(Objects::named("chosen")),
                ]),
            )
            .with_text("I — You may put a creature card from your hand onto the battlefield. If its mana cost contains {X}, it enters with a number of +1/+1 counters on it equal to the number of lands you control."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::DoubleCounters { on: Objects::Target(0), counter: None },
            )
            .with_text("II, III — Double the number of each kind of counter on target creature you control."),
        )
}
