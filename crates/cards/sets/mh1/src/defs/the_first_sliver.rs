use crate::ids::THE_FIRST_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// The First Sliver: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Sliver spells you cast have cascade.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FIRST_SLIVER,
        "The First Sliver",
        "{W}{U}{B}{R}{G}",
        &["Sliver"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::cascade())
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().subtype("Sliver"),
        ability: Box::new(Ability::cascade()),
    }))
}
