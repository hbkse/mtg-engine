use crate::helpers::*;
use crate::ids::YOUNG_DEATHCLAWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Young Deathclaws: Menace (This creature can't be blocked except by two or more creatures.)
// Each creature card in your graveyard has scavenge. The scavenge cost is equal to its mana cost. (Exile a creature card from your graveyard and pay its mana cost: Put a number of +1/+1 counters equal to that card's power on target creature. Scavenge only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUNG_DEATHCLAWS,
        "Young Deathclaws",
        "{2}{B}{G}",
        &["Lizard", "Mutant"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(have(
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .you_own(),
        Ability::scavenge_equal_to_mana_cost(),
    ))
}
