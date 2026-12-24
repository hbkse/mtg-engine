use crate::ids::EMBERHORN_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. When you do, it gets +1/+1 and gains menace until end of turn. (An exerted creature won't untap during your next untap step. A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERHORN_MINOTAUR,
        "Emberhorn Minotaur",
        "{3}{R}",
        &["Minotaur", "Warrior"],
        4,
        3,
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
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("When you do, it gets +1/+1 and gains menace until end of turn."),
    )
}
