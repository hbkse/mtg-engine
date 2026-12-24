use crate::helpers::*;
use crate::ids::SILENT_SUBMERSIBLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Silent Submersible: Whenever this Vehicle deals combat damage to a player or planeswalker, draw a card.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILENT_SUBMERSIBLE, "Silent Submersible", "{U}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_ability(
            Ability::triggered(
                combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player or planeswalker, draw a card."),
        )
        .with_ability(Ability::crew(2))
}
