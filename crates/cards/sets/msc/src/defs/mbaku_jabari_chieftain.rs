use crate::helpers::*;
use crate::ids::MBAKU_JABARI_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// M'Baku, Jabari Chieftain: At the beginning of your end step, if there is no monarch, target opponent becomes the monarch.
// Whenever a creature attacks one of your opponents, if that player is the monarch, that creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MBAKU_JABARI_CHIEFTAIN, "M'Baku, Jabari Chieftain", "{1}{G}{G}", &["Human", "Noble", "Warrior"], 4, 3)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::no_monarch(),
                vec![TargetSpec::opponent()],
                Effect::become_monarch(PlayerRef::Target(0)),
            )
            .with_text("At the beginning of your end step, if there is no monarch, target opponent becomes the monarch."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::Opponent)),
                Condition::is_the_monarch(PlayerRef::DefendingPlayer),
                vec![],
                Effect::seq(vec![
                    Effect::pump(Objects::Triggering, 1, 1),
                    Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
                ]),
            )
            .with_text("Whenever a creature attacks one of your opponents, if that player is the monarch, that creature gets +1/+1 and gains trample until end of turn."),
        )
}
