use crate::helpers::*;
use crate::ids::GUAC_MARSHMALLOW_PIZZA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Guac & Marshmallow Pizza: Flash
// When this artifact enters, target creature gets +2/+2 until end of turn. Untap it.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GUAC_MARSHMALLOW_PIZZA, "Guac & Marshmallow Pizza", "{G}")
        .with_subtypes(&["Food"])
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text(
                "When this artifact enters, target creature gets +2/+2 until end of turn. Untap it.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
}
