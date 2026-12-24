use crate::helpers::*;
use crate::ids::ANHELO_THE_PAINTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anhelo, the Painter: Deathtouch
// The first instant or sorcery spell you cast each turn has casualty 2. (As you cast that spell, you may sacrifice a creature with power 2 or greater. When you do, copy the spell and you may choose new targets for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANHELO_THE_PAINTER,
        "Anhelo, the Painter",
        "{U}{B}{R}",
        &["Vampire", "Assassin"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().nth_among_spells_this_turn(1, instant_or_sorcery_spell()),
        ability: Box::new(Ability::casualty(2)),
    }))
}
