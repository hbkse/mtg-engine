use crate::helpers::*;
use crate::ids::RAIN_OF_RICHES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Rain of Riches: When this enchantment enters, create two Treasure tokens.
// The first spell you cast each turn that mana from a Treasure was spent to cast has cascade. (When you cast the spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    // "That mana from a Treasure was spent to cast".
    let with_treasure_mana = || {
        ObjectFilter::spell().amount_for_it_at_least(
            Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::ManaFromSourcesSpentToCast(
                    ObjectFilter::permanent().subtype("Treasure"),
                ),
            },
            1,
        )
    };
    CardDefinition::enchantment(RAIN_OF_RICHES, "Rain of Riches", "{3}{R}{R}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("ncc", token_ids::TREASURE), 2))
                .with_text("When this enchantment enters, create two Treasure tokens."),
        )
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: with_treasure_mana().nth_among_spells_this_turn(1, with_treasure_mana()),
            ability: Box::new(Ability::cascade()),
        }))
}
