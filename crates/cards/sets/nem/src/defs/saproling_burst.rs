use crate::ids::SAPROLING_BURST;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Saproling Burst: Fading 7 (This enchantment enters with seven fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this enchantment: Create a green Saproling creature token. It has "This token's power and toughness are each equal to the number of fade counters on Saproling Burst."
// When this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SAPROLING_BURST, "Saproling Burst", "{4}{G}")
        .fading(7)
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::fade(),
                    count: 1,
                }],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(saproling_token(), 1).named("created"),
                    // Rule 607.2c: created with this enchantment.
                    Effect::Link(Objects::named("created")),
                ]),
            )
            .with_text("Remove a fade counter from this enchantment: Create a green Saproling creature token. It has \"This token's power and toughness are each equal to the number of fade counters on Saproling Burst.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::destroy_no_regeneration(Objects::LinkedToThis),
            )
            .with_text("When this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated."),
        )
}

/// The Saproling token (no Scryfall token set prints it): its power and
/// toughness are the fade counters on the Saproling Burst that created it
/// (ruling: "each token knows which Saproling Burst it came from"), none
/// once that has left the battlefield.
fn saproling_token() -> CardDefinition {
    let fade = || Amount::Quantity {
        of: Objects::Matching(ObjectFilter::permanent().created_this_token()),
        what: Quantity::Counters(CounterKind::fade()),
    };
    CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: fade(),
                toughness: fade(),
            },
        ))
}
