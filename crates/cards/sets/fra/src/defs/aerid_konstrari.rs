use crate::helpers::*;
use crate::ids::AERID_KONSTRARI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aerid Konstrari: Flying When Aerid Konstrari enters or dies, create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.") {6}: Create a Heartwood token. Then Aerid Konstrari gets +X/+0 until end of turn, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERID_KONSTRARI,
        "Aerid Konstrari",
        "{1}{R}{G}{G}",
        &["Elder", "Sphinx"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("fra", token_ids::HEARTWOOD), 1),
        )
        .with_text(
            "When Aerid Konstrari enters or dies, create a Heartwood token. (It's a red and green artifact with \"{T}: Add {R} or {G}.\")",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fra", token_ids::HEARTWOOD), 1),
                Effect::Pump {
                    what: Objects::This,
                    power: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("{6}: Create a Heartwood token. Then Aerid Konstrari gets +X/+0 until end of turn, where X is the number of artifacts you control."),
    )
}
