use crate::ids::WILD_MAGIC_SORCERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wild-Magic Sorcerer: The first spell you cast from exile each turn has cascade. (When you cast your first spell from exile, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    let from_exile = || ObjectFilter::spell().cast_from(FilterZone::Exile);
    CardDefinition::creature(
        WILD_MAGIC_SORCERER,
        "Wild-Magic Sorcerer",
        "{3}{R}",
        &["Orc", "Shaman", "Sorcerer"],
        4,
        3,
    )
    // Rule 702.85.
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: from_exile().nth_among_spells_this_turn(1, from_exile()),
        ability: Box::new(Ability::cascade()),
    }))
}
