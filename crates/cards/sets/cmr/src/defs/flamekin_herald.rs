use crate::ids::FLAMEKIN_HERALD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flamekin Herald: Commander spells you cast have cascade. (Whenever you cast a commander, exile cards from the top of your library until you exile a nonland card with lesser mana value. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_HERALD,
        "Flamekin Herald",
        "{2}{R}",
        &["Elemental", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().commander(),
        ability: Box::new(Ability::cascade()),
    }))
}
