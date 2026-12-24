use crate::ids::AGGRESSIVE_MINING;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Aggressive Mining: You can't play lands.
// Sacrifice a land: Draw two cards. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AGGRESSIVE_MINING, "Aggressive Mining", "{3}{R}")
        // Rules 305.1 / 101.2.
        .with_ability(Ability::Static(StaticAbility::cant_play_lands(Who::You)))
        .with_ability(
            // Rule 602.5b.
            Ability::activated_once_per_turn(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(Land).you_control(),
                )],
                vec![],
                Effect::draw(2),
            )
            .with_text("Sacrifice a land: Draw two cards. Activate only once each turn."),
        )
}
