use crate::ids::MIZZIUM_SKIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mizzium Skin: Target creature you control gets +0/+1 and gains hexproof until end of turn.
// Overload {1}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIZZIUM_SKIN, "Mizzium Skin", "{U}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            ]),
        )
        .with_overload(
            "{1}{U}",
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().you_control()),
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::creature().you_control()),
                    Keyword::Hexproof,
                ),
            ]),
        )
}
