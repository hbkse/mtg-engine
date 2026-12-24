use crate::ids::ROCK_SLIDE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rock Slide: Rock Slide deals X damage divided as you choose among any number of target attacking or blocking creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROCK_SLIDE, "Rock Slide", "{X}{R}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat()
                    .without_keyword(Keyword::Flying),
            )
            .divided_x(),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
