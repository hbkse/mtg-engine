use crate::helpers::*;
use crate::ids::RASSILON_THE_WAR_PRESIDENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Rassilon, the War President: At the beginning of your upkeep, you lose 2 life and exile the top card of your library. You may play that card for as long as it remains exiled.
// Each noncreature spell you cast from exile has conspire. (As you cast that spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose new targets for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RASSILON_THE_WAR_PRESIDENT,
        "Rassilon, the War President",
        "{3}{U}{B}",
        &["Time Lord", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::Controller),
                may_play_top(1, None, PlayUntil::WhileExiled),
            ]),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life and exile the top card of your library. You may play that card for as long as it remains exiled."),
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: noncreature_spell().cast_from(FilterZone::Exile),
        ability: Box::new(Ability::conspire()),
    }))
}
