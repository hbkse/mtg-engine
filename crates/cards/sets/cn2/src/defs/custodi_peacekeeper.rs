use crate::helpers::*;
use crate::ids::CUSTODI_PEACEKEEPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Custodi Peacekeeper: Reveal this card as you draft it and note how many cards you've drafted this draft round, including this card.
// {W}, {T}: Tap target creature with power less than or equal to the highest number you noted for cards named Custodi Peacekeeper.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Reveal this card as you draft it and note how many cards
    // you've drafted this draft round" never applied.
    CardDefinition::creature(
        CUSTODI_PEACEKEEPER,
        "Custodi Peacekeeper",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(refers_to_the_draft())
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            // The highest number noted is 0.
            vec![TargetSpec::object(ObjectFilter::creature().max_power(0))],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature with power less than or equal to the highest number you noted for cards named Custodi Peacekeeper."),
    )
}
