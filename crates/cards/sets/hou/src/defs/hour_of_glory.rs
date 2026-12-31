use crate::ids::HOUR_OF_GLORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hour of Glory: Exile target creature. If that creature was a God, its controller reveals their hand and exiles all cards from it with the same name as that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOUR_OF_GLORY, "Hour of Glory", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        {
            let their_hand = || {
                ObjectFilter::card_in_hand()
                    .controlled_by(ControllerFilter::TargetPlayerOrController(0))
            };
            Effect::seq(vec![
                // Rule 608.2h: it's a God as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().subtype("God"),
                    },
                    Effect::seq(vec![
                        Effect::Reveal(Objects::Matching(their_hand())),
                        Effect::exile(Objects::Matching(their_hand().shares(
                            SharedQuality::Name,
                            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                        ))),
                    ]),
                ),
                Effect::exile(Objects::Target(0)),
            ])
        },
    )
}
