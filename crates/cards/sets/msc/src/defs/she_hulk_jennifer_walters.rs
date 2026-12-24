use crate::helpers::*;
use crate::ids::SHE_HULK_JENNIFER_WALTERS;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// She-Hulk, Jennifer Walters: Trample
// {2}{R}, Sacrifice a land: Draw a card and put a +1/+1 counter on She-Hulk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHE_HULK_JENNIFER_WALTERS,
        "She-Hulk, Jennifer Walters",
        "{3}{R}",
        &["Gamma", "Berserker", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::plus_one_counters_on_self(1)]),
        )
        .with_text("{2}{R}, Sacrifice a land: Draw a card and put a +1/+1 counter on She-Hulk."),
    )
}
