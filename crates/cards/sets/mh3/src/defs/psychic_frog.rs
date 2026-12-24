use crate::helpers::combat_damage_to_player_or_planeswalker;
use crate::ids::PSYCHIC_FROG;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Psychic Frog: Whenever this creature deals combat damage to a player or planeswalker, draw a card.
// Discard a card: Put a +1/+1 counter on this creature.
// Exile three cards from your graveyard: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PSYCHIC_FROG, "Psychic Frog", "{U}{B}", &["Frog"], 1, 2)
        .with_ability(
            Ability::triggered(
                combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player or planeswalker, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Discard a card: Put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::exile_cards(
                    ObjectFilter::card_in_graveyard().you_own(),
                    3,
                )],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("Exile three cards from your graveyard: This creature gains flying until end of turn."),
        )
}
