use crate::helpers::*;
use crate::ids::ILLUSIONS_OF_GRANDEUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Illusions of Grandeur: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this enchantment enters, you gain 20 life.
// When this enchantment leaves the battlefield, you lose 20 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ILLUSIONS_OF_GRANDEUR, "Illusions of Grandeur", "{3}{U}")
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(20))
                .with_text("When this enchantment enters, you gain 20 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                lose(20, PlayerRef::Controller),
            )
            .with_text("When this enchantment leaves the battlefield, you lose 20 life."),
        )
}
