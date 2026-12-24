use crate::ids::SWORD_OF_THE_MEEK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sword of the Meek: Equipped creature gets +1/+2.
// Equip {2}
// Whenever a 1/1 creature you control enters, you may return this card from your graveyard to the battlefield, then attach it to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWORD_OF_THE_MEEK, "Sword of the Meek", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(
            // Rule 113.6k: it triggers only while this card is in the
            // graveyard.
            Ability::triggered_from_graveyard(
                Trigger::enters(
                    ObjectFilter::creature()
                        .you_control()
                        .min_power(1)
                        .max_power(1)
                        .min_toughness(1)
                        .max_toughness(1),
                ),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::put_onto_battlefield(Objects::This).named("entered"),
                        Effect::Attach {
                            what: Objects::named("entered"),
                            to: Objects::Triggering,
                        },
                    ])),
                },
            )
            .with_text("Whenever a 1/1 creature you control enters, you may return this card from your graveyard to the battlefield, then attach it to that creature."),
        )
}
