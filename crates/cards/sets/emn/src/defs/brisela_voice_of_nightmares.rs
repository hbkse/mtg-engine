use crate::ids::{BRISELA_VOICE_OF_NIGHTMARES, BRUNA_THE_FADING_LIGHT, GISELA_THE_BROKEN_BLADE};
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Brisela, Voice of Nightmares (the combined back face of Bruna, the Fading Light and Gisela, the Broken Blade, rule 713.1):
// Flying, first strike, vigilance, lifelink
// Your opponents can't cast spells with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISELA_VOICE_OF_NIGHTMARES,
        "Brisela, Voice of Nightmares",
        "",
        &["Eldrazi", "Angel"],
        9,
        10,
    )
    .legendary()
    .meld_back_face([BRUNA_THE_FADING_LIGHT, GISELA_THE_BROKEN_BLADE])
    .with_keywords(&[
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Lifelink,
    ])
    // Rule 101.2.
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().max_mana_value(3),
        casters: Who::Opponent,
    }))
}
