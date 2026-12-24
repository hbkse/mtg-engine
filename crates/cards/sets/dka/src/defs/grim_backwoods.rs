use crate::helpers::*;
use crate::ids::GRIM_BACKWOODS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Grim Backwoods: {T}: Add {C}.
// {2}{B}{G}, {T}, Sacrifice a creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(GRIM_BACKWOODS, "Grim Backwoods")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}{G}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}{B}{G}, {T}, Sacrifice a creature: Draw a card."),
        )
}
