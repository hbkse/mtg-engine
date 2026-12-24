use crate::helpers::*;
use crate::ids::FURIOUS_RISE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};

// Furious Rise: At the beginning of your end step, if you control a creature with power 4 or greater, exile the top card of your library. You may play that card until you exile another card with this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FURIOUS_RISE, "Furious Rise", "{2}{R}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_control_one(creatures_you_control().min_power(4)),
            vec![],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                // Rules 611.2a, 607.2a: until its linked ability exiles
                // another card with it.
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::UntilSourceExilesAnother,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("At the beginning of your end step, if you control a creature with power 4 or greater, exile the top card of your library. You may play that card until you exile another card with this enchantment."),
    )
}
