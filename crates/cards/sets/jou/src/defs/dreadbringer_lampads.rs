use crate::helpers::*;
use crate::ids::DREADBRINGER_LAMPADS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dreadbringer Lampads: Constellation — Whenever this creature or another enchantment you control enters, target creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADBRINGER_LAMPADS,
        "Dreadbringer Lampads",
        "{4}{B}",
        &["Nymph"],
        4,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Intimidate),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, target creature gains intimidate until end of turn."),
    )
}
