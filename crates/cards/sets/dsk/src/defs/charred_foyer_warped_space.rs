use crate::helpers::*;
use crate::ids::CHARRED_FOYER_WARPED_SPACE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Charred Foyer // Warped Space
// Charred Foyer: At the beginning of your upkeep, exile the top card of your library. You may play it this turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Warped Space: Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast from exile.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = CHARRED_FOYER_WARPED_SPACE;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Charred Foyer", "{3}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::step_begins(Step::Upkeep, Who::You),
                    vec![],
                    may_play_top(1, None, PlayUntil::EndOfTurn),
                )
                .with_text("At the beginning of your upkeep, exile the top card of your library. You may play it this turn."),
            ),
        CardDefinition::enchantment(id, "Warped Space", "{4}{R}{R}")
            .with_subtypes(&["Room"])
            // Rule 118.9: {0} is an alternative cost, not "without paying
            // its mana cost"; once each turn for this permanent.
            .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
                spells: ObjectFilter::card_in_exile(),
                cost: cost("{0}"),
                once_each_turn: true,
                casters: mtg_engine_core::ability::Who::You,
                x_is: None,
                other: vec![], as_though_flash: false,
})),
    )
}
