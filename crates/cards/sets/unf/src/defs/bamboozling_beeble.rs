use crate::helpers::*;
use crate::ids::BAMBOOZLING_BEEBLE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mechanics::dice::IgnoredRoll;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bamboozling Beeble: Protection from Robots
// {1}, {T}: The next time target player would roll one or more dice this turn, instead they roll that many dice plus one and you choose one of those rolls to ignore.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAMBOOZLING_BEEBLE, "Bamboozling Beeble", "{U}", &["Beeble"], 1, 1)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).subtype("Robot"),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::player()],
                // Rules 706.6 / 614.1a.
                Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::RollExtraDie {
                        who: Who::TargetPlayer(0),
                        ignoring: IgnoredRoll::Chosen,
                        next_time: true,
                    },
                ),
            )
            .with_text("{1}, {T}: The next time target player would roll one or more dice this turn, instead they roll that many dice plus one and you choose one of those rolls to ignore."),
        )
}
