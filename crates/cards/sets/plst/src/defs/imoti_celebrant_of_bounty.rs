use crate::ids::IMOTI_CELEBRANT_OF_BOUNTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Imoti, Celebrant of Bounty: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Spells you cast with mana value 6 or greater have cascade.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMOTI_CELEBRANT_OF_BOUNTY,
        "Imoti, Celebrant of Bounty",
        "{3}{G}{U}",
        &["Snake", "Druid"],
        3,
        1,
    )
    .legendary()
    .with_ability(Ability::cascade())
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().min_mana_value(6),
        ability: Box::new(Ability::cascade()),
    }))
}
