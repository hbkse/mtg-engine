use crate::helpers::*;
use crate::ids::STRONGHOLD_OVERSEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stronghold Overseer: Flying
// Shadow (This creature can block or be blocked by only creatures with shadow.)
// {B}{B}: Creatures with shadow get +1/+0 until end of turn and creatures without shadow get -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_OVERSEER,
        "Stronghold Overseer",
        "{3}{B}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Shadow])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{B}{B}"))],
            vec![],
            // Rule 611.2c: only the creatures on the battlefield as it resolves.
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().with_keyword(Keyword::Shadow)),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::Pump {
                    what: Objects::Matching(
                        ObjectFilter::creature().without_keyword(Keyword::Shadow),
                    ),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("{B}{B}: Creatures with shadow get +1/+0 until end of turn and creatures without shadow get -1/-0 until end of turn."),
    )
}
