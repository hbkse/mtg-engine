use crate::helpers::*;
use crate::ids::GRAHAM_OBRIEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Graham O'Brien: Paradox — Whenever you cast a spell from anywhere other than your hand, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAHAM_OBRIEN, "Graham O'Brien", "{1}{G}", &["Human", "Pilot"], 2, 2)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            create_food(),
        )
        .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, create a Food token."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
