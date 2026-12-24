use crate::ids::TRELANE_SQUIRE_OF_GOTHOS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trelane, Squire of Gothos: Vigilance (Attacking doesn't cause this creature to tap.)
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Trelane can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRELANE_SQUIRE_OF_GOTHOS,
        "Trelane, Squire of Gothos",
        "{5}{U}",
        &["Q"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
