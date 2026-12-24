use crate::ids::LAVA_RUNNER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lava Runner: Haste
// Whenever this creature becomes the target of a spell or ability, that spell or ability's controller sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVA_RUNNER, "Lava Runner", "{1}{R}{R}", &["Lizard"], 2, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature becomes the target of a spell or ability, that spell or ability's controller sacrifices a land of their choice."),
        )
}
