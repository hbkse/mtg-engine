use crate::helpers::*;
use crate::ids::GRASPING_SHADOWS_SHADOWS_LAIR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;

// Grasping Shadows: Whenever a creature you control attacks alone, it gains deathtouch and lifelink until end of turn. Put a dread counter on this enchantment. Then if there are three or more dread counters on it, transform it.
// // Shadows' Lair: (Transforms from Grasping Shadows.)
// {T}: Add {B}.
// {B}, {T}, Remove a dread counter from this land: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        GRASPING_SHADOWS_SHADOWS_LAIR,
        "Grasping Shadows",
        "{3}{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
                Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
                put_counters(Objects::This, named("dread"), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("dread")),
                        },
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever a creature you control attacks alone, it gains deathtouch and lifelink until end of turn. Put a dread counter on this enchantment. Then if there are three or more dread counters on it, transform it."),
    )
    .with_back_face(
        CardDefinition::land(GRASPING_SHADOWS_SHADOWS_LAIR, "Shadows' Lair")
            .with_subtypes(&["Cave"])
            .with_ability(Ability::tap_for_mana(ManaType::Black))
            .with_ability(
                Ability::activated(
                    vec![
                        mana("{B}"),
                        Cost::Tap,
                        Cost::RemoveCounters {
                            counter: named("dread"),
                            count: 1,
                        },
                    ],
                    vec![],
                    Effect::seq(vec![
                        Effect::draw(1),
                        lose(1, PlayerRef::Controller),
                    ]),
                )
                .with_text("{B}, {T}, Remove a dread counter from this land: You draw a card and you lose 1 life."),
            ),
    )
}
