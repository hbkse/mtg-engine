use crate::ids::HAZY_HOMUNCULUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hazy Homunculus: This creature can't be blocked as long as defending player controls an untapped land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZY_HOMUNCULUS,
        "Hazy Homunculus",
        "{1}{U}",
        &["Homunculus", "Illusion"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Blockers are always the defending player's.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().whose_controller_controls(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .tapped(false),
            ),
        ),
    }))
}
