use crate::ids::DRANA_AND_LINVALA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Drana and Linvala: Flying, vigilance
// Activated abilities of creatures your opponents control can't be activated.
// Drana and Linvala has all activated abilities of all creatures your opponents control. You may spend mana as though it were mana of any color to activate those abilities.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().opponent_controls();
    CardDefinition::creature(
        DRANA_AND_LINVALA,
        "Drana and Linvala",
        "{1}{W}{W}{B}",
        &["Vampire", "Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    // Rules 602.5 / 101.2: mana abilities included.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(theirs())))
    // Rule 613.1f: layer 6, activated abilities only.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        theirs(),
        false,
    )))
    // Rule 609.4b: any mana, colorless included. Its only activated
    // abilities are the ones it has this way.
    .with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
        any_type: false,
        mana: None,
        abilities_of: ObjectFilter::attached_self(),
    }))
}
