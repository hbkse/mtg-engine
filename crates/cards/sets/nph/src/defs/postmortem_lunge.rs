use crate::helpers::*;
use crate::ids::POSTMORTEM_LUNGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Postmortem Lunge: ({B/P} can be paid with either {B} or 2 life.)
// Return target creature card with mana value X from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POSTMORTEM_LUNGE, "Postmortem Lunge", "{X}{B/P}").spell(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            // Rule 611.2a: no duration stated, so it keeps haste.
            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
            // Rule 603.7c: the creature that returned.
            at_next_end_step(Effect::exile(Objects::named("entered"))),
        ]),
    )
}
