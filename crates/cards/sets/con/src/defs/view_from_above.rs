use crate::helpers::*;
use crate::ids::VIEW_FROM_ABOVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// View from Above: Target creature gains flying until end of turn. If you control a white permanent, return View from Above to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIEW_FROM_ABOVE, "View from Above", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            // Rule 608.2n: the spell goes to its owner's hand as it resolves.
            Effect::when(
                you_control_one(ObjectFilter::permanent().color(Color::White)),
                Effect::ReturnToHand(Objects::This),
            ),
        ]),
    )
}
