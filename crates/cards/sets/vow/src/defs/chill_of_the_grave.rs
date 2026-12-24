use crate::helpers::*;
use crate::ids::CHILL_OF_THE_GRAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chill of the Grave: This spell costs {1} less to cast if you control a Zombie.
// Tap target creature. It doesn't untap during its controller's next untap step.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHILL_OF_THE_GRAVE, "Chill of the Grave", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Zombie").you_control(),
            )),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                Effect::draw(1),
            ]),
        )
}
