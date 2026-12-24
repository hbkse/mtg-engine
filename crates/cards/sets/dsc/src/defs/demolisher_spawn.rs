use crate::helpers::*;
use crate::ids::DEMOLISHER_SPAWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Demolisher Spawn: Trample, haste
// Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, other attacking creatures get +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMOLISHER_SPAWN,
        "Demolisher Spawn",
        "{5}{G}{G}",
        &["Horror"],
        7,
        7,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            delirium(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().attacking().other()),
                4,
                4,
            ),
        )
        .with_text("Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, other attacking creatures get +4/+4 until end of turn."),
    )
}
