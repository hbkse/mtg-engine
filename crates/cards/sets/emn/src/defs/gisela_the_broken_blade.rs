use crate::helpers::*;
use crate::ids::{BRISELA_VOICE_OF_NIGHTMARES, BRUNA_THE_FADING_LIGHT, GISELA_THE_BROKEN_BLADE};
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gisela, the Broken Blade: Flying, first strike, lifelink
// At the beginning of your end step, if you both own and control Gisela and a creature named Bruna, the Fading Light, exile them, then meld them into Brisela, Voice of Nightmares.
pub fn card() -> CardDefinition {
    let bruna = || ObjectFilter::creature().named("Bruna, the Fading Light");
    CardDefinition::creature(
        GISELA_THE_BROKEN_BLADE,
        "Gisela, the Broken Blade",
        "{2}{W}{W}",
        &["Angel", "Horror"],
        4,
        3,
    )
    .legendary()
    .melds_with(BRUNA_THE_FADING_LIGHT, BRISELA_VOICE_OF_NIGHTMARES)
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        // Rules 701.42a / 713.1a; 603.4 intervening "if".
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_own_and_control_this_and(bruna()),
            vec![],
            Effect::meld_with(bruna().you_own().you_control()),
        )
        .with_text("At the beginning of your end step, if you both own and control Gisela and a creature named Bruna, the Fading Light, exile them, then meld them into Brisela, Voice of Nightmares."),
    )
}
