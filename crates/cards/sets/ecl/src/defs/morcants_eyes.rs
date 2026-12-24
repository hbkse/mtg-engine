use crate::helpers::*;
use crate::ids::MORCANTS_EYES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Morcant's Eyes: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {4}{G}{G}, Sacrifice this enchantment: Create X 2/2 black and green Elf creature tokens, where X is the number of Elf cards in your graveyard. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // Rule 308.1: a Kindred enchantment with a creature type (308.2).
    CardDefinition::enchantment(MORCANTS_EYES, "Morcant's Eyes", "{1}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
                .with_text("At the beginning of your upkeep, surveil 1."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Mana(cost("{4}{G}{G}")), Cost::SacrificeThis],
                vec![],
                // X is counted as it resolves: the sacrificed enchantment is
                // an Elf card in the graveyard by then (rule 608.2h).
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("ecl", token_ids::ELF_2_2_BLACK_GREEN)),
                    count: count(ObjectFilter::card_in_graveyard().you_own().subtype("Elf")),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("{4}{G}{G}, Sacrifice this enchantment: Create X 2/2 black and green Elf creature tokens, where X is the number of Elf cards in your graveyard. Activate only as a sorcery."),
        )
}
