use crate::helpers::*;
use crate::ids::WAN_SHI_TONG_LIBRARIAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Wan Shi Tong, Librarian: Flash
// Flying, vigilance
// When Wan Shi Tong enters, put X +1/+1 counters on him. Then draw half X cards, rounded down.
// Whenever an opponent searches their library, put a +1/+1 counter on Wan Shi Tong and draw a card.
pub fn card() -> CardDefinition {
    // Rule 107.3m: the X of the spell he was.
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ValueOfX,
    };
    CardDefinition::creature(
        WAN_SHI_TONG_LIBRARIAN,
        "Wan Shi Tong, Librarian",
        "{X}{U}{U}",
        &["Bird", "Spirit"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Flash, Flying, Vigilance])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: x(),
            },
            // Rule 107.1a: rounded down, as the card says.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Half {
                    of: Box::new(x()),
                    round_up: false,
                },
            },
        ]))
        .with_text("When Wan Shi Tong enters, put X +1/+1 counters on him. Then draw half X cards, rounded down."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::searches_library(Who::Opponent, true),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
        )
        .with_text("Whenever an opponent searches their library, put a +1/+1 counter on Wan Shi Tong and draw a card."),
    )
}
