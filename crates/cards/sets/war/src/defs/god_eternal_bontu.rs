use crate::helpers::*;
use crate::ids::GOD_ETERNAL_BONTU;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// God-Eternal Bontu: Menace
// When God-Eternal Bontu enters, sacrifice any number of other permanents, then draw that many cards.
// When God-Eternal Bontu dies or is put into exile from the battlefield, you may put her into her owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOD_ETERNAL_BONTU, "God-Eternal Bontu", "{3}{B}{B}", &["Zombie", "God"], 5, 6).legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().other(),
                ).named("chosen"),
                Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("sacrificed"),
                },
            ]))
            .with_text("When God-Eternal Bontu enters, sacrifice any number of other permanents, then draw that many cards."),
        )
        .with_ability(god_eternal_return(
            "When God-Eternal Bontu dies or is put into exile from the battlefield, you may put her into her owner's library third from the top.",
        ))
}
