use crate::helpers::*;
use crate::ids::EPISTOLARY_LIBRARIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Epistolary Librarian: Veil of Time — Whenever this creature attacks, you may cast a spell with mana value X or less from your hand without paying its mana cost, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EPISTOLARY_LIBRARIAN, "Epistolary Librarian", "{2}{W}{U}", &["Astartes", "Wizard"], 3, 4)
        .with_ability(
            Ability::when_attacks(
                // The spell's mana value is judged as it's cast (601.3).
                Effect::may_cast(Objects::Matching(ObjectFilter::card_in_hand().you_own()), true)
                    .cast_mana_value_at_most(count(ObjectFilter::creature().attacking())),
            )
            .with_text("Veil of Time — Whenever this creature attacks, you may cast a spell with mana value X or less from your hand without paying its mana cost, where X is the number of attacking creatures."),
        )
}
