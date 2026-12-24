use crate::ids::TAUNT;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Taunt: During target player's next turn, creatures that player controls attack you if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAUNT, "Taunt", "{U}").spell(
        vec![TargetSpec::player()],
        // Rules 508.1d / 611.2c: a rule for that turn, so creatures they get during it must attack too.
        Effect::ForAsLongAs {
            condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
            effect: Box::new(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Restriction {
                    filter: ObjectFilter::creature().controlled_by_target(0),
                    restriction: Restriction::AttacksPlayerIfAble(Who::You),
                },
            )),
        },
    )
}
