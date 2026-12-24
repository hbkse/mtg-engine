use crate::ids::THUNDERBREAK_REGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunderbreak Regent: Flying
// Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THUNDERBREAK_REGENT, "Thunderbreak Regent", "{2}{R}{R}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::permanent().you_control().subtype("Dragon"), Who::Opponent),
            vec![],
            Effect::damage(3, PlayerRef::Triggering),
        )
        .with_text("Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, this creature deals 3 damage to that player."),
    )
}
