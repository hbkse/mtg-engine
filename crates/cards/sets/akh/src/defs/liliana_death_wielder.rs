use crate::helpers::*;
use crate::ids::LILIANA_DEATH_WIELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Liliana, Death Wielder: +2: Put a -1/-1 counter on up to one target creature.
// −3: Destroy target creature with a -1/-1 counter on it.
// −10: Return all creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_DEATH_WIELDER,
        "Liliana, Death Wielder",
        "{5}{B}{B}",
        "Liliana",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("+2: Put a -1/-1 counter on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature with a -1/-1 counter on it."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(creature_card_in_your_graveyard())),
        )
        .with_text("−10: Return all creature cards from your graveyard to the battlefield."),
    )
}
