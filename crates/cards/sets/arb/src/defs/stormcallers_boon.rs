use crate::helpers::*;
use crate::ids::STORMCALLERS_BOON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stormcaller's Boon: Sacrifice this enchantment: Creatures you control gain flying until end of turn.
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORMCALLERS_BOON, "Stormcaller's Boon", "{2}{W}{U}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::gain_ability(
                    Objects::Matching(creatures_you_control()),
                    Ability::Keyword(Keyword::Flying),
                ),
            )
            .with_text(
                "Sacrifice this enchantment: Creatures you control gain flying until end of turn.",
            ),
        )
        .with_ability(Ability::cascade())
}
