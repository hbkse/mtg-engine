use crate::helpers::*;
use crate::ids::MARDU_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mardu Monument: When this artifact enters, search your library for a basic Mountain, Plains, or Swamp card, reveal it, put it into your hand, then shuffle.
// {2}{R}{W}{B}, {T}, Sacrifice this artifact: Create three 1/1 red Warrior creature tokens. They gain menace and haste until end of turn. Activate only as a sorcery. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARDU_MONUMENT, "Mardu Monument", "{2}")
        .with_ability(monument_search(["Mountain", "Plains", "Swamp"]))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{R}{W}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("tdm", token_ids::WARRIOR_1_1_RED), 3).named("created"),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Menace),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                ]),
            )
            .with_text("{2}{R}{W}{B}, {T}, Sacrifice this artifact: Create three 1/1 red Warrior creature tokens. They gain menace and haste until end of turn. Activate only as a sorcery."),
        )
}
