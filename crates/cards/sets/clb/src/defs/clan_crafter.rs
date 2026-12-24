use crate::helpers::*;
use crate::ids::CLAN_CRAFTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Clan Crafter: Commander creatures you own have "{2}, Sacrifice an artifact: Put a +1/+1 counter on this creature and draw a card."
pub fn card() -> CardDefinition {
    background(CLAN_CRAFTER, "Clan Crafter", "{1}{U}").with_ability(commander_creatures_have(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
        )
        .with_text(
            "{2}, Sacrifice an artifact: Put a +1/+1 counter on this creature and draw a card.",
        ),
    ))
}
