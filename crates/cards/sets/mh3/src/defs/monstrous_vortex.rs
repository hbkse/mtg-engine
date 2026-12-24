use crate::helpers::*;
use crate::ids::MONSTROUS_VORTEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Monstrous Vortex: Whenever you cast a creature spell with power 5 or greater, discover X, where X is that spell's mana value. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MONSTROUS_VORTEX, "Monstrous Vortex", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .min_power(5),
            ),
            vec![],
            Effect::discover(PlayerRef::Controller, that_spells_mana_value()),
        )
        .with_text("Whenever you cast a creature spell with power 5 or greater, discover X, where X is that spell's mana value."),
    )
}
