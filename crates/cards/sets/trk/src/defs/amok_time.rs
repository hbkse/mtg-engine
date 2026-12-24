use crate::helpers::*;
use crate::ids::AMOK_TIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Amok Time: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Target creature you control fights up to one target creature an opponent controls.
// II — You gain 3 life.
// III — Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::saga(AMOK_TIME, "Amok Time", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![
                    TargetSpec::object(creatures_you_control()),
                    TargetSpec::object(opponents_creature()).optional(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("I — Target creature you control fights up to one target creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], Effect::gain_life(3))
                .with_text("II — You gain 3 life."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("III — Return target creature card from your graveyard to your hand."),
        )
}
