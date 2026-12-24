use crate::ids::WEAPON_SURGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Weapon Surge: Target creature you control gets +1/+0 and gains first strike until end of turn.
// Overload {1}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(WEAPON_SURGE, "Weapon Surge", "{R}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
        .with_overload(
            "{1}{R}",
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::creature().you_control()),
                    Keyword::FirstStrike,
                ),
            ]),
        )
}
