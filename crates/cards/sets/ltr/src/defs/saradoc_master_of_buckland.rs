use crate::helpers::*;
use crate::ids::SARADOC_MASTER_OF_BUCKLAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Saradoc, Master of Buckland: Whenever Saradoc or another nontoken creature you control with power 2 or less enters, create a 1/1 white Halfling creature token.
// Tap two other untapped Halflings you control: Saradoc gets +2/+0 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SARADOC_MASTER_OF_BUCKLAND, "Saradoc, Master of Buckland", "{3}{W}", &["Halfling", "Citizen"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().token(false).max_power(2).other(),
                ])),
                vec![],
                Effect::create_tokens(token("ltr", token_ids::HALFLING), 1),
            )
            .with_text("Whenever Saradoc or another nontoken creature you control with power 2 or less enters, create a 1/1 white Halfling creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent()
                        .subtype("Halfling")
                        .you_control()
                        .tapped(false)
                        .other(),
                    2,
                )],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                ]),
            )
            .with_text("Tap two other untapped Halflings you control: Saradoc gets +2/+0 and gains lifelink until end of turn."),
        )
}
