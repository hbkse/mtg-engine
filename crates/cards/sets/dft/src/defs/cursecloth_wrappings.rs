use crate::helpers::*;
use crate::ids::CURSECLOTH_WRAPPINGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cursecloth Wrappings: Zombies you control get +1/+1.
// {T}: Target creature card in your graveyard gains embalm until end of turn. The embalm cost is equal to its mana cost. (Exile that card and pay its embalm cost: Create a token that's a copy of it, except it's a white Zombie in addition to its other types and has no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CURSECLOTH_WRAPPINGS, "Cursecloth Wrappings", "{2}{B}{B}")
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Zombie").you_control(),
            1,
            1,
        ))
        .with_ability(
            // Rules 702.128a / 613.1f: embalm granted to the card in the
            // graveyard, its cost the card's mana cost.
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::gain_ability(Objects::Target(0), Ability::embalm_equal_to_mana_cost()),
            )
            .with_text("{T}: Target creature card in your graveyard gains embalm until end of turn. The embalm cost is equal to its mana cost."),
        )
}
