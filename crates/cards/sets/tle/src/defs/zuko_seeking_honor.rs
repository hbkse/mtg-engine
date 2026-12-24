use crate::helpers::*;
use crate::ids::ZUKO_SEEKING_HONOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Zuko, Seeking Honor: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// Whenever you cast a noncreature spell, Zuko gains first strike until end of turn.
// Whenever Zuko deals combat damage to a player, put a +1/+1 counter on him.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUKO_SEEKING_HONOR,
        "Zuko, Seeking Honor",
        "{2}{B/R}",
        &["Human", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text(
            "Whenever you cast a noncreature spell, Zuko gains first strike until end of turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever Zuko deals combat damage to a player, put a +1/+1 counter on him."),
    )
}
