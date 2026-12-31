use crate::helpers::*;
use crate::ids::HUMBLER_OF_MORTALS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Humbler of Mortals: Constellation — Whenever this creature or another enchantment you control enters, creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUMBLER_OF_MORTALS,
        "Humbler of Mortals",
        "{4}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, creatures you control gain trample until end of turn."),
    )
}
