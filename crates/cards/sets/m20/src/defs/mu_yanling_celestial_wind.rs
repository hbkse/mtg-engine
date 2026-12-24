use crate::ids::MU_YANLING_CELESTIAL_WIND;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mu Yanling, Celestial Wind: +1: Until your next turn, up to one target creature gets -5/-0.
// −3: Return up to two target creatures to their owners' hands.
// −7: Creatures you control with flying get +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        MU_YANLING_CELESTIAL_WIND,
        "Mu Yanling, Celestial Wind",
        "{4}{U}{U}",
        "Yanling",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -5, 0))),
        )
        .with_text("+1: Until your next turn, up to one target creature gets -5/-0."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("−3: Return up to two target creatures to their owners' hands."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            // Rule 611.2c: the creatures are fixed as it resolves.
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature().you_control().with_keyword(Flying),
                ),
                power: Amount::Fixed(5),
                toughness: Amount::Fixed(5),
            },
        )
        .with_text("−7: Creatures you control with flying get +5/+5 until end of turn."),
    )
}
