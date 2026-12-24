use crate::helpers::*;
use crate::ids::CURSE_OF_LEECHES_LEECHING_LURKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Curse of Leeches // Leeching Lurker
// Curse of Leeches: Enchant player
// As this permanent transforms into Curse of Leeches, attach it to a player.
// At the beginning of enchanted player's upkeep, they lose 1 life and you gain 1 life.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Leeching Lurker: Lifelink
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_LEECHES_LEECHING_LURKER,
        "Curse of Leeches",
        "{2}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(Ability::as_transforms_into(Effect::attach_to_a_player(
        Objects::This,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::EnchantedPlayer),
                Effect::gain_life(1),
            ]),
        )
        .with_text(
            "At the beginning of enchanted player's upkeep, they lose 1 life and you gain 1 life.",
        ),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            CURSE_OF_LEECHES_LEECHING_LURKER,
            "Leeching Lurker",
            "",
            &["Leech", "Horror"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(Ability::nightbound()),
    )
}
