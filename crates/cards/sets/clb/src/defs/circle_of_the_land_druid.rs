use crate::helpers::*;
use crate::ids::CIRCLE_OF_THE_LAND_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Circle of the Land Druid: When this creature enters, you may mill four cards. (You may put the top four cards of your library into your graveyard.)
// Natural Recovery — When this creature dies, return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CIRCLE_OF_THE_LAND_DRUID, "Circle of the Land Druid", "{1}{G}", &["Gnome", "Druid"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }),
            })
            .with_text("When this creature enters, you may mill four cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Natural Recovery — When this creature dies, return target land card from your graveyard to your hand."),
        )
}
