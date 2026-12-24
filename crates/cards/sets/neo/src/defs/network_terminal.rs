use crate::helpers::*;
use crate::ids::NETWORK_TERMINAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Network Terminal: {T}: Add one mana of any color.
// {1}, {T}, Tap another untapped artifact you control: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NETWORK_TERMINAL, "Network Terminal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::tap_matching(ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other()
                            .tapped(false), 1),
                ],
                vec![],
                loot(),
            )
            .with_text("{1}, {T}, Tap another untapped artifact you control: Draw a card, then discard a card."),
        )
}
