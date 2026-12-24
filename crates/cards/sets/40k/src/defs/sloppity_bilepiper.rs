use crate::helpers::*;
use crate::ids::SLOPPITY_BILEPIPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sloppity Bilepiper: Jolly Gutpipes — {2}, {T}, Sacrifice a creature: The next creature spell you cast this turn has cascade. (When you next cast a creature spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLOPPITY_BILEPIPER,
        "Sloppity Bilepiper",
        "{3}{B}",
        &["Demon"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
                ability: Box::new(Ability::cascade()),
            },
        )
        .with_text("Jolly Gutpipes — {2}, {T}, Sacrifice a creature: The next creature spell you cast this turn has cascade."),
    )
}
