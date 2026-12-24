use crate::helpers::*;
use crate::ids::POLLYWOG_PRODIGY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Pollywog Prodigy: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Whenever an opponent casts a noncreature spell with mana value less than this creature's power, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLLYWOG_PRODIGY,
        "Pollywog Prodigy",
        "{1}{U}",
        &["Frog", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::triggered(
            // Rule 603.2: compared as the spell is cast, not again as the
            // ability resolves.
            Trigger::casts(
                Who::Opponent,
                noncreature_spell().max_mana_value_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                )),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent casts a noncreature spell with mana value less than this creature's power, draw a card."),
    )
}
