use crate::helpers::*;
use crate::ids::TEFERIS_IMP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Teferi's Imp: Flying
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// Whenever this creature phases out, discard a card.
// Whenever this creature phases in, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEFERIS_IMP, "Teferi's Imp", "{2}{U}", &["Imp"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Phasing])
        .with_ability(
            Ability::triggered(
                Trigger::phases_out(ObjectFilter::attached_self()),
                vec![],
                discard(1),
            )
            .with_text("Whenever this creature phases out, discard a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::phases_in(ObjectFilter::attached_self()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature phases in, draw a card."),
        )
}
