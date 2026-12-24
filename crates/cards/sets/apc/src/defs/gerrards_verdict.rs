use crate::helpers::*;
use crate::ids::GERRARDS_VERDICT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gerrard's Verdict: Target player discards two cards. You gain 3 life for each land card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GERRARDS_VERDICT, "Gerrard's Verdict", "{W}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            }
            .named("discarded"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .among(Objects::named("discarded")),
                    )),
                    3,
                ),
            },
        ]),
    )
}
