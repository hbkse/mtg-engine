use crate::ids::FEN_HAULER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Fen Hauler: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// This creature can't be blocked by artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEN_HAULER, "Fen Hauler", "{6}{B}", &["Insect"], 5, 5)
        .with_ability(Ability::improvise())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            ),
        }))
}
