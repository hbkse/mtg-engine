use crate::helpers::*;
use crate::ids::FEY_STEED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fey Steed: Whenever this creature attacks, another target attacking creature you control gains indestructible until end of turn.
// Whenever a creature or planeswalker you control becomes the target of a spell or ability an opponent controls, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEY_STEED, "Fey Steed", "{2}{W}{W}", &["Elk"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().attacking().other())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            )
            .with_text("Whenever this creature attacks, another target attacking creature you control gains indestructible until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::targeted(creature_or_planeswalker().you_control(), Who::Opponent),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever a creature or planeswalker you control becomes the target of a spell or ability an opponent controls, you may draw a card."),
        )
}
