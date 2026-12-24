use crate::helpers::*;
use crate::ids::COURAGEOUS_RESOLVE;
use mtg_engine_core::ability::{Ability, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Courageous Resolve: Up to one target creature you control gains protection from each of your opponents until end of turn. Draw a card. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything controlled by those players.)
// Fateful hour — If you have 5 or less life, you can't lose life this turn, you can't lose the game this turn, and your opponents can't win the game this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COURAGEOUS_RESOLVE, "Courageous Resolve", "{2}{W}").spell(
        vec![TargetSpec::object(creatures_you_control()).optional()],
        Effect::seq(vec![
            // Rule 702.16k: from your opponents, whoever controls the
            // creature later.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).controlled_by_that_player(),
                    ),
                )),
            },
            Effect::draw(1),
            Effect::when(
                fateful_hour(),
                Effect::grant_player_abilities(vec![
                    // Rule 119.8: nor is life paid.
                    Ability::Static(StaticAbility::Cant(vec![ProposedEvent::life_lost(
                        Who::You,
                    )])),
                    Ability::Static(StaticAbility::cant_lose_nor_opponents_win()),
                ]),
            ),
        ]),
    )
}
