use crate::helpers::*;
use crate::ids::ALEX_WILDER_RUNAWAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Alex Wilder, Runaway: Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere other than your hand, it gets +2/+0 and gains haste until end of turn.
// Escape—{2}{R}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALEX_WILDER_RUNAWAY, "Alex Wilder, Runaway", "{1}{R}", &["Human", "Hero", "Villain"], 1, 3)
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control(),
            ])),
            // Rules 601.2a / 601.2i: you cast it, and not from your own hand
            // (an opponent's hand isn't yours).
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent()
                    .cast_by(ControllerFilter::You)
                    .not_cast_from_hand(),
            },
            vec![],
            Effect::seq(vec![
                Effect::pump(Objects::Triggering, 2, 0),
                Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
            ]),
        )
        .with_text("Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere other than your hand, it gets +2/+0 and gains haste until end of turn."),
    )
    .with_ability(Ability::escape("{2}{R}", 3))
}
