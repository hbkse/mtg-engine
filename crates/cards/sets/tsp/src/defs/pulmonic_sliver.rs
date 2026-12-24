use crate::ids::PULMONIC_SLIVER;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pulmonic Sliver: All Sliver creatures have flying.
// All Slivers have "If this permanent would be put into a graveyard, you may put it on top of its owner's library instead."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PULMONIC_SLIVER,
        "Pulmonic Sliver",
        "{3}{W}{W}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Flying,
    ))
    // Rules 614.1a / 616.1: the Sliver's controller chooses as it would be
    // put into a graveyard (`Decision::OptionalReplacement`); several put on
    // top together are ordered by their owner (401.4).
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Optional(Box::new(Instead::PutOnTopOfLibrary)),
        })),
    }))
}
