use crate::helpers::*;
use crate::ids::SKOPHOS_WARLEADER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skophos Warleader: {R}, Sacrifice another creature or an enchantment: This creature gets +1/+0 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKOPHOS_WARLEADER,
        "Skophos Warleader",
        "{4}{R}",
        &["Minotaur", "Warrior"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature().other(),
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                ])),
            ],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("{R}, Sacrifice another creature or an enchantment: This creature gets +1/+0 and gains menace until end of turn."),
    )
}
