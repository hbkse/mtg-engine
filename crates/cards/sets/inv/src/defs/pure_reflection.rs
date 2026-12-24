use crate::ids::PURE_REFLECTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pure Reflection: Whenever a player casts a creature spell, destroy all Reflections. Then that player creates an X/X white Reflection creature token, where X is the mana value of that spell.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints it.
    let reflection =
        CardDefinition::creature_token("Reflection", &[Color::White], &["Reflection"], 0, 0);
    CardDefinition::enchantment(PURE_REFLECTION, "Pure Reflection", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().subtype("Reflection"),
                )),
                Effect::sized_tokens_for(
                    PlayerRef::Triggering,
                    reflection,
                    Amount::Fixed(1),
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
            ]),
        )
        .with_text("Whenever a player casts a creature spell, destroy all Reflections. Then that player creates an X/X white Reflection creature token, where X is the mana value of that spell."),
    )
}
