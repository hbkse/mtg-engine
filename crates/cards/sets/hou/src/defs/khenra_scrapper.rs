use crate::ids::KHENRA_SCRAPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Menace
// You may exert this creature as it attacks. When you do, it gets +2/+0 until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHENRA_SCRAPPER,
        "Khenra Scrapper",
        "{2}{R}",
        &["Jackal", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("When you do, it gets +2/+0 until end of turn."),
    )
}
