use crate::helpers::*;
use crate::ids::ARDOZ_COBBLER_OF_WAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ardoz, Cobbler of War: Haste
// Whenever Ardoz or another creature you control enters, that creature gets +2/+0 until end of turn.
// {3}{R}: Create a 1/1 red Goblin creature token with haste. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARDOZ_COBBLER_OF_WAR, "Ardoz, Cobbler of War", "{1}{R}", &["Goblin", "Shaman"], 1, 1)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::pump(Objects::Triggering, 2, 0),
        ).with_text("Whenever Ardoz or another creature you control enters, that creature gets +2/+0 until end of turn."))
        .with_ability(Ability::activated_sorcery(
            vec![mana("{3}{R}")],
            vec![],
            Effect::create_tokens(token("j22", token_ids::GOBLIN_1_1_RED).with_keywords(&[Keyword::Haste]), 1),
        ).with_text("{3}{R}: Create a 1/1 red Goblin creature token with haste. Activate only as a sorcery."))
}
