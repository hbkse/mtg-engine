use crate::helpers::*;
use crate::ids::MONKEY_CAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Monkey Cage: When a creature enters, sacrifice this artifact and create X 2/2 green Monkey creature tokens, where X is that creature's mana value.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints it.
    let monkey = CardDefinition::creature_token("Monkey", &[Color::Green], &["Monkey"], 2, 2);
    CardDefinition::artifact(MONKEY_CAGE, "Monkey Cage", "{5}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            // The tokens don't depend on the sacrifice (609.3).
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    monkey,
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
            ]),
        )
        .with_text("When a creature enters, sacrifice this artifact and create X 2/2 green Monkey creature tokens, where X is that creature's mana value."),
    )
}
