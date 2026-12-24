use crate::helpers::*;
use crate::ids::SPELL_SATCHEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Spell Satchel: Magecraft — Whenever you cast or copy an instant or sorcery spell, put a book counter on this artifact.
// {T}, Remove a book counter from this artifact: Add {C}.
// {3}, {T}, Remove three book counters from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPELL_SATCHEL, "Spell Satchel", "{2}")
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![],
                put_counters(Objects::This, named("book"), 1),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, put a book counter on this artifact."),
        )
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("book"),
                    count: 1,
                },
            ],
            Effect::add_mana(ManaType::Colorless),
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("book"),
                        count: 3,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, {T}, Remove three book counters from this artifact: Draw a card."),
        )
}
