use crate::helpers::*;
use crate::ids::GOD_ETERNAL_RHONAS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// God-Eternal Rhonas: Deathtouch
// When God-Eternal Rhonas enters, double the power of each other creature you control until end of turn. Those creatures gain vigilance until end of turn.
// When God-Eternal Rhonas dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOD_ETERNAL_RHONAS,
        "God-Eternal Rhonas",
        "{3}{G}{G}",
        &["Zombie", "God"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::double_power(Objects::Matching(creatures_you_control().other())),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().other()),
                Keyword::Vigilance,
            ),
        ]))
        .with_text("When God-Eternal Rhonas enters, double the power of each other creature you control until end of turn. Those creatures gain vigilance until end of turn."),
    )
    .with_ability(god_eternal_return(
        "When God-Eternal Rhonas dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
    ))
}
