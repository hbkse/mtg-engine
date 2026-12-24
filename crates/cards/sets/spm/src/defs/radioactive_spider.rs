use crate::helpers::*;
use crate::ids::RADIOACTIVE_SPIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Radioactive Spider: Reach, deathtouch
// Fateful Bite — {2}, Sacrifice this creature: Search your library for a Spider Hero card, reveal it, put it into your hand, then shuffle. Activate only as a sorcery.
// (Fateful Bite is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADIOACTIVE_SPIDER, "Radioactive Spider", "{G}", &["Spider"], 1, 1)
        .with_keywords(&[Reach, Deathtouch])
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::Search {
                    shuffle: true,
                    // Both subtypes: two predicates (`subtype` twice
                    // would mean either).
                    filter: ObjectFilter::card_in_library()
                        .with(Predicate::Subtype(strings(&["Spider"])))
                        .with(Predicate::Subtype(strings(&["Hero"]))),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            )
            .with_text("Fateful Bite — {2}, Sacrifice this creature: Search your library for a Spider Hero card, reveal it, put it into your hand, then shuffle. Activate only as a sorcery."),
        )
}
