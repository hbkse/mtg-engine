use crate::helpers::*;
use crate::ids::INTRUDING_SOULRAGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Intruding Soulrager: Vigilance
// {T}, Sacrifice a Room: This creature deals 2 damage to each opponent. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTRUDING_SOULRAGER,
        "Intruding Soulrager",
        "{U}{R}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Room").you_control()),
            ],
            vec![],
            Effect::seq(vec![damage_each_opponent(2), Effect::draw(1)]),
        )
        .with_text(
            "{T}, Sacrifice a Room: This creature deals 2 damage to each opponent. Draw a card.",
        ),
    )
}
