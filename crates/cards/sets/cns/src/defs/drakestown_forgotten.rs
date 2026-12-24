use crate::helpers::*;
use crate::ids::DRAKESTOWN_FORGOTTEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drakestown Forgotten: This creature enters with X +1/+1 counters on it, where X is the number of creature cards in all graveyards.
// {2}{B}, Remove a +1/+1 counter from this creature: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAKESTOWN_FORGOTTEN,
        "Drakestown Forgotten",
        "{4}{B}",
        &["Zombie"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(count(
        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), remove_plus_one_counter()],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{2}{B}, Remove a +1/+1 counter from this creature: Target creature gets -1/-1 until end of turn."),
    )
}
