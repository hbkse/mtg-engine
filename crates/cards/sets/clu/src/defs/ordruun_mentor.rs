use crate::ids::ORDRUUN_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ordruun Mentor: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Whenever you attack a player, target creature that's attacking that player gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORDRUUN_MENTOR, "Ordruun Mentor", "{2}{R/W}", &["Minotaur", "Soldier"], 3, 2)
        .with_ability(Ability::mentor())
        .with_ability(
            // Rule 508.3e: once for each player you attack.
            Ability::triggered(
                Trigger::AttacksPlayer {
                    attacker: Who::You,
                    defender: Who::Any,
                },
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking_player(ControllerFilter::TriggeringPlayer),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            )
            .with_text("Whenever you attack a player, target creature that's attacking that player gains first strike until end of turn."),
        )
}
