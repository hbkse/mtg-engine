use crate::helpers::*;
use crate::ids::VIGORSPORE_WURM;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vigorspore Wurm: Undergrowth — When this creature enters, target creature gains vigilance and gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.
// This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGORSPORE_WURM,
        "Vigorspore Wurm",
        "{5}{G}",
        &["Wurm"],
        6,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Vigilance),
                // X is determined as the ability resolves.
                Effect::Pump {
                    what: Objects::Target(0),
                    power: undergrowth(),
                    toughness: undergrowth(),
                },
            ]),
        )
        .with_text("Undergrowth — When this creature enters, target creature gains vigilance and gets +X/+X until end of turn, where X is the number of creature cards in your graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
