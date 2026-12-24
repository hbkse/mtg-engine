use crate::helpers::*;
use crate::ids::FAITHS_SHIELD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Faith's Shield: Target permanent you control gains protection from the color of your choice until end of turn.
// Fateful hour — If you have 5 or less life, instead you and each permanent you control gain protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    let protection =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color());
    CardDefinition::instant(FAITHS_SHIELD, "Faith's Shield", "{W}").spell(
        vec![TargetSpec::permanent().you_control()],
        Effect::seq(vec![
            // One color, chosen as it resolves, for you and your permanents
            // alike (rules 608.2d, 702.16a); fixed into what each gains.
            Effect::ChooseColor,
            Effect::if_else(
                fateful_hour(),
                Effect::seq(vec![
                    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                        protection(),
                    ))]),
                    Effect::gain_ability(
                        Objects::Matching(ObjectFilter::permanent().you_control()),
                        protection(),
                    ),
                ]),
                Effect::gain_ability(Objects::Target(0), protection()),
            ),
        ]),
    )
}
