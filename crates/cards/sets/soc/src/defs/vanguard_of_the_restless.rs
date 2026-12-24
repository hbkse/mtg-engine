use crate::helpers::*;
use crate::ids::VANGUARD_OF_THE_RESTLESS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Vanguard of the Restless: Flying
// Spirits you control get +1/+1 for each time you've cast your commander from the command zone this game.
// Whenever a Spirit you control enters, you may pay {2}{W}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let spirits = || ObjectFilter::permanent().subtype("Spirit").you_control();
    CardDefinition::creature(
        VANGUARD_OF_THE_RESTLESS,
        "Vanguard of the Restless",
        "{2}{W}",
        &["Spirit", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: spirits(),
        power: Amount::times_commander_cast(),
        toughness: Amount::times_commander_cast(),
    }))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::enters(spirits()),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: mtg_engine_core::effect::ResolutionCost::Mana {
                    mana: cost("{2}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever a Spirit you control enters, you may pay {2}{W}. If you do, return this card from your graveyard to the battlefield."),
    )
}
