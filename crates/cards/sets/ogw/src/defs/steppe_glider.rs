use crate::helpers::*;
use crate::ids::STEPPE_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steppe Glider: Flying, vigilance
// {1}{W}: Target creature with a +1/+1 counter on it gains flying and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEPPE_GLIDER, "Steppe Glider", "{4}{W}", &["Elemental"], 2, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
                )],
                Effect::seq(vec![
                    Effect::gain_keyword(mtg_engine_core::effect::Objects::Target(0), Keyword::Flying),
                    Effect::gain_keyword(
                        mtg_engine_core::effect::Objects::Target(0),
                        Keyword::Vigilance,
                    ),
                ]),
            )
            .with_text("{1}{W}: Target creature with a +1/+1 counter on it gains flying and vigilance until end of turn."),
        )
}
