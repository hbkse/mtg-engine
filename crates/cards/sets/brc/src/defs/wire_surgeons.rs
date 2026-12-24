use crate::helpers::*;
use crate::ids::WIRE_SURGEONS;
use mtg_engine_core::ability::{Ability, Keyword, KeywordCost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wire Surgeons: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Each artifact creature card in your graveyard has encore. Its encore cost is equal to its mana cost. (Exile it and pay its mana cost: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIRE_SURGEONS,
        "Wire Surgeons",
        "{4}{B}{B}",
        &["Human", "Artificer"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_own(),
        ability: Box::new(Ability::Encore(KeywordCost::ItsManaCost)),
    }))
}
