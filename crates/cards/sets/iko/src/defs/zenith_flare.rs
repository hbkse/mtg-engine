use crate::ids::ZENITH_FLARE;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zenith Flare: Zenith Flare deals X damage to any target and you gain X life, where X is the number of cards with a cycling ability in your graveyard.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_keyword_ability(KeywordAbility::Cycling, true),
        ),
        what: Aggregate::Count,
    };
    CardDefinition::instant(ZENITH_FLARE, "Zenith Flare", "{2}{R}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: x(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]),
    )
}
