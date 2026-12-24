use crate::helpers::*;
use crate::ids::WITCH_OF_THE_MOORS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Witch of the Moors: Deathtouch
// At the beginning of your end step, if you gained life this turn, each opponent sacrifices a creature of their choice and you return up to one target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WITCH_OF_THE_MOORS, "Witch of the Moors", "{3}{B}{B}", &["Human", "Warlock"], 4, 4)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                gained_life_this_turn(),
                vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                ]),
            )
            .with_text("At the beginning of your end step, if you gained life this turn, each opponent sacrifices a creature of their choice and you return up to one target creature card from your graveyard to your hand."),
        )
}
