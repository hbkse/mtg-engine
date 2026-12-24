use crate::helpers::*;
use crate::ids::CID_TIMELESS_ARTIFICER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cid, Timeless Artificer: Artifact creatures and Heroes you control get +1/+1 for each Artificer you control and each Artificer card in your graveyard.
// A deck can have any number of cards named Cid, Timeless Artificer.
// Cycling {W}{U} ({W}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    // Artificers you control, plus Artificer cards in your graveyard.
    let artificers = || {
        Amount::Minus(
            Box::new(count(
                ObjectFilter::permanent().subtype("Artificer").you_control(),
            )),
            Box::new(Amount::Scaled(
                Box::new(count(
                    ObjectFilter::card_in_graveyard()
                        .subtype("Artificer")
                        .you_control(),
                )),
                -1,
            )),
        )
    };
    CardDefinition::creature(
        CID_TIMELESS_ARTIFICER,
        "Cid, Timeless Artificer",
        "{2}{W}{U}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        // "Artifact creatures" is both types (the builders' `with_type`
        // would widen to "or"), "and Heroes" a second alternative.
        filter: creatures_you_control().any_of(vec![
            ObjectFilter::permanent().with(Predicate::Type(vec![CardType::Artifact])),
            ObjectFilter::permanent().subtype("Hero"),
        ]),
        power: artificers(),
        toughness: artificers(),
    }))
    .with_ability(Ability::cycling("{W}{U}"))
}
