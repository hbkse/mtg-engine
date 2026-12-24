use crate::helpers::*;
use crate::ids::NECROGEN_SPELLBOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Necrogen Spellbomb: {B}, Sacrifice this artifact: Target player discards a card.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NECROGEN_SPELLBOMB, "Necrogen Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("{B}, Sacrifice this artifact: Target player discards a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Sacrifice this artifact: Draw a card."),
        )
}
