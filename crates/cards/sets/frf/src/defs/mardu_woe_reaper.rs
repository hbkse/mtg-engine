use crate::ids::MARDU_WOE_REAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mardu Woe-Reaper: Whenever this creature or another Warrior you control enters, you may exile target creature card from a graveyard. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_WOE_REAPER,
        "Mardu Woe-Reaper",
        "{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Warrior").you_control(),
            ])),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::gain_life(1),
                ])),
            },
        )
        .with_text("Whenever this creature or another Warrior you control enters, you may exile target creature card from a graveyard. If you do, you gain 1 life."),
    )
}
