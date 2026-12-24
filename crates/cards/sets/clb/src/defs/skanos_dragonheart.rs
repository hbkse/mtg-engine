use crate::helpers::*;
use crate::ids::SKANOS_DRAGONHEART;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Skanos Dragonheart: Whenever Skanos Dragonheart attacks, it gets +X/+X until end of turn, where X is the greatest power among other Dragons you control and Dragon cards in your graveyard.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    let x = || {
        Amount::at_least_zero(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent()
                    .subtype("Dragon")
                    .you_control()
                    .other(),
                ObjectFilter::card_in_graveyard()
                    .subtype("Dragon")
                    .you_own(),
            ])),
            what: Aggregate::GreatestPower,
        })
    };
    CardDefinition::creature(SKANOS_DRAGONHEART, "Skanos Dragonheart", "{4}{G}", &["Dragon", "Ranger"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::ChooseABackground])
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: x(),
                toughness: x(),
            })
            .with_text("Whenever Skanos Dragonheart attacks, it gets +X/+X until end of turn, where X is the greatest power among other Dragons you control and Dragon cards in your graveyard."),
        )
}
