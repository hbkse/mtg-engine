use crate::helpers::*;
use crate::ids::HAGRA_DIABOLIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hagra Diabolist: Whenever this creature or another Ally you control enters, you may have target player lose life equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAGRA_DIABOLIST,
        "Hagra Diabolist",
        "{4}{B}",
        &["Ogre", "Shaman", "Ally"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: count(ObjectFilter::permanent().you_control().subtype("Ally")),
                }),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have target player lose life equal to the number of Allies you control."),
    )
}
