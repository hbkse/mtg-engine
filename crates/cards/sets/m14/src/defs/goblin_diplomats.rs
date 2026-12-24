use crate::ids::GOBLIN_DIPLOMATS;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Diplomats: {T}: Each creature attacks this turn if able.
// Rule 611.2c: a requirement for the turn, so it also applies to creatures
// that arrive later this turn (a player ability until end of turn).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_DIPLOMATS,
        "Goblin Diplomats",
        "{1}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::attacks_this_turn_if_able(),
            })]),
        )
        .with_text("{T}: Each creature attacks this turn if able."),
    )
}
