use crate::ids::BITTERBLADE_WARRIOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. When you do, it gets +1/+0 and gains deathtouch until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BITTERBLADE_WARRIOR,
        "Bitterblade Warrior",
        "{1}{G}",
        &["Jackal", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            ]),
        )
        .with_text("When you do, it gets +1/+0 and gains deathtouch until end of turn."),
    )
}
