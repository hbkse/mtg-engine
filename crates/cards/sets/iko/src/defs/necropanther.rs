use crate::helpers::*;
use crate::ids::NECROPANTHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Necropanther: Mutate {2}{W/B}{W/B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, return target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROPANTHER,
        "Necropanther",
        "{1}{W}{B}",
        &["Cat", "Nightmare"],
        3,
        3,
    )
    .mutate("{2}{W/B}{W/B}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever this creature mutates, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
