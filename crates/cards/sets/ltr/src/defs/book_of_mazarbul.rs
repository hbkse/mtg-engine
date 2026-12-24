use crate::helpers::*;
use crate::ids::BOOK_OF_MAZARBUL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Book of Mazarbul: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// II — Amass Orcs 2.
// III — Creatures you control get +1/+0 and gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BOOK_OF_MAZARBUL, "Book of Mazarbul", "{2}{R}")
        .with_ability(
            Ability::chapter(&[1], vec![], Effect::amass_you("Orc", 1))
                .with_text("I — Amass Orcs 1."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], Effect::amass_you("Orc", 2))
                .with_text("II — Amass Orcs 2."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    pump_all(creatures_you_control(), Amount::Fixed(1)),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Menace,
                    ),
                ]),
            )
            .with_text("III — Creatures you control get +1/+0 and gain menace until end of turn."),
        )
}
