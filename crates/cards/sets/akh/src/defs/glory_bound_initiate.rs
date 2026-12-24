use crate::ids::GLORY_BOUND_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. When you do, it gets +1/+3 and gains lifelink until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORY_BOUND_INITIATE,
        "Glory-Bound Initiate",
        "{1}{W}",
        &["Human", "Warrior"],
        3,
        1,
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
                    toughness: Amount::Fixed(3),
                },
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            ]),
        )
        .with_text("When you do, it gets +1/+3 and gains lifelink until end of turn."),
    )
}
