use crate::helpers::*;
use crate::ids::ARMORED_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Armored Guardian: {1}{W}{W}: Target creature you control gains protection from the color of your choice until end of turn.
// {1}{U}{U}: This creature gains shroud until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMORED_GUARDIAN, "Armored Guardian", "{3}{W}{U}", &["Cat", "Soldier"], 2, 5)    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}")],
            vec![TargetSpec::creature().you_control()],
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
        .with_text("{1}{W}{W}: Target creature you control gains protection from the color of your choice until end of turn."),
    )    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{1}{U}{U}: This creature gains shroud until end of turn."),
    )
}
