use crate::helpers::*;
use crate::ids::FULL_STEAM_AHEAD;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Full Steam Ahead: Until end of turn, each creature you control gets +2/+2 and gains trample and "This creature can't be blocked by more than one creature."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FULL_STEAM_AHEAD, "Full Steam Ahead", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 2),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::attached_self(),
                    restriction: Restriction::MaxBlockers(1),
                }),
            ),
        ]),
    )
}
