use crate::helpers::*;
use crate::ids::CHANI_BLADE_OF_SIETCH_TABR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chani, Blade of Sietch Tabr: Double strike
// You may play an additional land on each of your turns.
// Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature. If that land is a Desert, that creature gains vigilance, hexproof, and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHANI_BLADE_OF_SIETCH_TABR, "Chani, Blade of Sietch Tabr", "{3}{R}{G}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::Static(StaticAbility::AdditionalLand))
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_counter(Objects::Target(0)),
                    // Rule 608.2h: the land as it is, or last existed.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Desert"),
                        },
                        Effect::seq(vec![
                            Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                        ]),
                    ),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature. If that land is a Desert, that creature gains vigilance, hexproof, and haste until end of turn."),
        )
}
