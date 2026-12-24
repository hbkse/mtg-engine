use crate::helpers::*;
use crate::ids::TATTERMUNGE_WITCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tattermunge Witch: {R}{G}: Each blocked creature gets +1/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    let blocked = || Objects::Matching(ObjectFilter::creature().with(Predicate::Blocked));
    CardDefinition::creature(
        TATTERMUNGE_WITCH,
        "Tattermunge Witch",
        "{1}{R/G}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}")],
            vec![],
            // Rule 611.2c: the creatures blocked as it resolves.
            Effect::seq(vec![
                Effect::Pump {
                    what: blocked(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(blocked(), Keyword::Trample),
            ]),
        )
        .with_text("{R}{G}: Each blocked creature gets +1/+0 and gains trample until end of turn."),
    )
}
