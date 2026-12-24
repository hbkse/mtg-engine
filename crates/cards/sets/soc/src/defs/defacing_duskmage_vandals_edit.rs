use crate::helpers::*;
use crate::ids::DEFACING_DUSKMAGE_VANDALS_EDIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Defacing Duskmage: Deathtouch
// Whenever an opponent draws their second card each turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Vandal's Edit: Draw two cards. Each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFACING_DUSKMAGE_VANDALS_EDIT,
        "Defacing Duskmage",
        "{W}{B}",
        &["Dog", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, Some(2)),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever an opponent draws their second card each turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(DEFACING_DUSKMAGE_VANDALS_EDIT, "Vandal's Edit", "{1}{W}{B}")
            .spell(
                vec![],
                Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::EachPlayer)]),
            ),
    )
}
