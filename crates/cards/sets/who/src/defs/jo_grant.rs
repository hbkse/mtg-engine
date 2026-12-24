use crate::helpers::*;
use crate::ids::JO_GRANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jo Grant: Each historic card in your hand has cycling {2}{W}. ({2}{W}, Discard that card: Draw a card.)
// Whenever you cycle a card, put a +1/+1 counter on Jo Grant.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(JO_GRANT, "Jo Grant", "{2}{W}", &["Human", "Soldier"], 3, 2)
        .legendary()
        // Rule 702.29a: cycling functions from the hand.
        .with_ability(have(
            ObjectFilter::card_in_hand().you_own().historic(),
            Ability::cycling("{2}{W}"),
        ))
        .with_ability(
            Ability::triggered(you_cycle(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Whenever you cycle a card, put a +1/+1 counter on Jo Grant."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
