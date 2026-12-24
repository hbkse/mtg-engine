use crate::helpers::*;
use crate::ids::MIRROR_OF_GALADRIEL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;

// Mirror of Galadriel: {5}, {T}: Scry 1, then draw a card. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_OF_GALADRIEL, "Mirror of Galadriel", "{2}")
        .legendary()
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(count(
                    creatures_you_control().supertype(Supertype::Legendary),
                )),
                ..ActivatedAbility::new(
                    vec![mana("{5}"), Cost::Tap],
                    vec![],
                    Effect::seq(vec![Effect::scry(1), Effect::draw(1)]),
                )
            })
            .with_text("{5}, {T}: Scry 1, then draw a card. This ability costs {1} less to activate for each legendary creature you control."),
        )
}
