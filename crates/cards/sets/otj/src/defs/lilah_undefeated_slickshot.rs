use crate::helpers::*;
use crate::ids::LILAH_UNDEFEATED_SLICKSHOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lilah, Undefeated Slickshot: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever you cast a multicolored instant or sorcery spell from your hand, exile that spell instead of putting it into your graveyard as it resolves. If you do, it becomes plotted. (You may cast it as a sorcery on a later turn without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILAH_UNDEFEATED_SLICKSHOT,
        "Lilah, Undefeated Slickshot",
        "{1}{U}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        // Rules 608.2n / 702.170c.
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell().multicolored().cast_from_hand()),
            vec![],
            Effect::exile_as_it_resolves_plotted(Objects::Triggering),
        )
        .with_text("Whenever you cast a multicolored instant or sorcery spell from your hand, exile that spell instead of putting it into your graveyard as it resolves. If you do, it becomes plotted."),
    )
}
