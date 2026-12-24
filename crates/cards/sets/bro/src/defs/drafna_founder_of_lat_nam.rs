use crate::helpers::*;
use crate::ids::DRAFNA_FOUNDER_OF_LAT_NAM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drafna, Founder of Lat-Nam: {1}{U}: Return target artifact you control to its owner's hand.
// {3}, {T}: Copy target artifact spell you control. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAFNA_FOUNDER_OF_LAT_NAM,
        "Drafna, Founder of Lat-Nam",
        "{1}{U}",
        &["Human", "Artificer", "Advisor"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{U}: Return target artifact you control to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::copy_spell_same_targets(0),
        )
        .with_text("{3}, {T}: Copy target artifact spell you control. (The copy becomes a token.)"),
    )
}
