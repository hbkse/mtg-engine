use crate::helpers::*;
use crate::ids::VRASKA_REGAL_GORGON;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Vraska, Regal Gorgon: +2: Put a +1/+1 counter on up to one target creature. That creature gains menace until end of turn.
// −3: Destroy target creature.
// −10: For each creature card in your graveyard, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_REGAL_GORGON,
        "Vraska, Regal Gorgon",
        "{5}{B}{G}",
        "Vraska",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Menace),
            ]),
        )
        .with_text("+2: Put a +1/+1 counter on up to one target creature. That creature gains menace until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: undergrowth(),
            },
        )
        .with_text("−10: For each creature card in your graveyard, put a +1/+1 counter on each creature you control."),
    )
}
