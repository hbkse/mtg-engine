use crate::helpers::*;
use crate::ids::MINDSHRIEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mindshrieker: Flying
// {2}: Target player mills a card. This creature gets +X/+X until end of turn, where X is the milled card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDSHRIEKER, "Mindshrieker", "{1}{U}", &["Spirit", "Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                }.named("milled"),
                // Rules 701.17c-d: wherever it went, and the sum if several
                // were milled.
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Aggregate {
                        over: Objects::named("milled"),
                        what: Aggregate::TotalManaValue,
                    },
                    toughness: Amount::Aggregate {
                        over: Objects::named("milled"),
                        what: Aggregate::TotalManaValue,
                    },
                },
            ]),
        )
        .with_text("{2}: Target player mills a card. This creature gets +X/+X until end of turn, where X is the milled card's mana value."))
}
