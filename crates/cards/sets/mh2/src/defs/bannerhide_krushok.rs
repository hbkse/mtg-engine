use crate::ids::BANNERHIDE_KRUSHOK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Bannerhide Krushok: Trample
// Reinforce 2—{1}{G} ({1}{G}, Discard this card: Put two +1/+1 counters on target creature.)
// Scavenge {5}{G}{G} ({5}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANNERHIDE_KRUSHOK,
        "Bannerhide Krushok",
        "{3}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::reinforce(Amount::Fixed(2), "{1}{G}"))
    .with_ability(Ability::scavenge("{5}{G}{G}"))
}
