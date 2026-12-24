use crate::helpers::*;
use crate::ids::GREATER_STONE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Greater Stone Spirit: This creature can't be blocked by creatures with flying.
// {2}{R}: Until end of turn, target creature gets +0/+2 and gains "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_STONE_SPIRIT,
        "Greater Stone Spirit",
        "{4}{R}{R}",
        &["Elemental", "Spirit"],
        4,
        4,
    )
    // Rule 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 0, 2),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                        .with_text("{R}: This creature gets +1/+0 until end of turn."),
                ),
            ]),
        )
        .with_text("{2}{R}: Until end of turn, target creature gets +0/+2 and gains \"{R}: This creature gets +1/+0 until end of turn.\""),
    )
}
