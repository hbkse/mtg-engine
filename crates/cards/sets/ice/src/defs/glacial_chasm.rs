use crate::helpers::*;
use crate::ids::GLACIAL_CHASM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Glacial Chasm: Cumulative upkeep—Pay 2 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this land enters, sacrifice a land.
// Creatures you control can't attack.
// Prevent all damage that would be dealt to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(GLACIAL_CHASM, "Glacial Chasm")
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Life {
                amount: Amount::Fixed(2),
            },
            "Cumulative upkeep—Pay 2 life.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this land enters, sacrifice a land."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::CantAttack,
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: None,
            amount: Default::default(),
            then: None,
        }))
}
