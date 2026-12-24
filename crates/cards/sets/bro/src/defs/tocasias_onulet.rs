use crate::ids::TOCASIAS_ONULET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Tocasia's Onulet: When this creature leaves the battlefield, you gain 2 life.
// Unearth {3}{W} ({3}{W}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOCASIAS_ONULET,
        "Tocasia's Onulet",
        "{5}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(Trigger::this_leaves(), vec![], Effect::gain_life(2))
            .with_text("When this creature leaves the battlefield, you gain 2 life."),
    )
    .with_ability(Ability::unearth("{3}{W}"))
}
