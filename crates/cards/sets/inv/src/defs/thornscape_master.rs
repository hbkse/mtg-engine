use crate::helpers::*;
use crate::ids::THORNSCAPE_MASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Thornscape Master: {R}{R}, {T}: This creature deals 2 damage to target creature.
// {W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THORNSCAPE_MASTER, "Thornscape Master", "{2}{G}{G}", &["Human", "Wizard"], 2, 2)    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{R}{R}, {T}: This creature deals 2 damage to target creature."),
    )    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                    ),
                ),
            ]),
        )
        .with_text("{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn."),
    )
}
