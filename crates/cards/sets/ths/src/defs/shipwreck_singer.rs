use crate::helpers::*;
use crate::ids::SHIPWRECK_SINGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shipwreck Singer: Flying
// {1}{U}: Target creature an opponent controls attacks this turn if able.
// {1}{B}, {T}: Attacking creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPWRECK_SINGER,
        "Shipwreck Singer",
        "{U}{B}",
        &["Siren"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(opponents_creature())],
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        )
        .with_text("{1}{U}: Target creature an opponent controls attacks this turn if able."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    mtg_engine_core::target::ObjectFilter::creature().attacking(),
                ),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("{1}{B}, {T}: Attacking creatures get -1/-1 until end of turn."),
    )
}
