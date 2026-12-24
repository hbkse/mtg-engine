use crate::helpers::*;
use crate::ids::RAVOS_SOULTENDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ravos, Soultender: Flying
// Other creatures you control get +1/+1.
// At the beginning of your upkeep, you may return target creature card from your graveyard to your hand.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVOS_SOULTENDER,
        "Ravos, Soultender",
        "{3}{W}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, you may return target creature card from your graveyard to your hand.",
        ),
    )
}
