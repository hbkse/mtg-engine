use crate::helpers::*;
use crate::ids::HERALD_OF_HADAR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Herald of Hadar: Circle of Death — {5}{B}: Roll a d20.
// 1—9 | Each opponent loses 2 life.
// 10—19 | Each opponent loses 2 life and you gain 2 life.
// 20 | Each opponent loses 2 life and you gain 2 life. Create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_HADAR,
        "Herald of Hadar",
        "{4}{B}",
        &["Human", "Warlock"],
        4,
        4,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::activated(
            vec![mana("{5}{B}")],
            vec![],
            Effect::roll_die(
                20,
                vec![
                    (1, 9, lose(2, PlayerRef::EachOpponent)),
                    (10, 19, drain(2)),
                    (
                        20,
                        20,
                        Effect::seq(vec![
                            drain(2),
                            Effect::create_tokens(token("afr", token_ids::TREASURE), 2),
                        ]),
                    ),
                ],
            ),
        )
        .with_text("Circle of Death — {5}{B}: Roll a d20."),
    )
}
