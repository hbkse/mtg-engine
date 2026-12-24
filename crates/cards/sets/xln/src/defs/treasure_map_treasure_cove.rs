use crate::helpers::*;
use crate::ids::TREASURE_MAP_TREASURE_COVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Treasure Map: {1}, {T}: Scry 1. Put a landmark counter on this artifact. Then if there are three or more landmark counters on it, remove those counters, transform this artifact, and create three Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// // Treasure Cove: (Transforms from Treasure Map.)
// {T}: Add {C}.
// {T}, Sacrifice a Treasure: Draw a card.
pub fn card() -> CardDefinition {
    let landmarks = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("landmark")),
    };
    CardDefinition::artifact(TREASURE_MAP_TREASURE_COVE, "Treasure Map", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    put_counters(Objects::This, named("landmark"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: landmarks(),
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("landmark"),
                                count: landmarks(),
                            },
                            Effect::Transform(Objects::This),
                            Effect::create_tokens(token("lci", token_ids::TREASURE), 3),
                        ]),
                    ),
                ]),
            )
            .with_text("{1}, {T}: Scry 1. Put a landmark counter on this artifact. Then if there are three or more landmark counters on it, remove those counters, transform this artifact, and create three Treasure tokens."),
        )
        .with_back_face(
            CardDefinition::land(TREASURE_MAP_TREASURE_COVE, "Treasure Cove")
                .with_ability(Ability::tap_for_mana(ManaType::Colorless))
                .with_ability(
                    Ability::activated(
                        vec![
                            Cost::Tap,
                            Cost::SacrificeMatching(
                                ObjectFilter::permanent().subtype("Treasure").you_control(),
                            ),
                        ],
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text("{T}, Sacrifice a Treasure: Draw a card."),
                ),
        )
}
