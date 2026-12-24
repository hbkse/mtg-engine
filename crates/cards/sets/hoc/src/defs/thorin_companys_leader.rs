use crate::helpers::*;
use crate::ids::THORIN_COMPANYS_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thorin, Company's Leader: Whenever a Dwarf you control deals combat damage to a player or battle, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// {10}: Creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORIN_COMPANYS_LEADER,
        "Thorin, Company's Leader",
        "{4}{R}",
        &["Dwarf", "Warrior"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_combat_damage_to_player_or_battle(
                ObjectFilter::permanent().subtype("Dwarf").you_control(),
            ),
            vec![],
            Effect::create_tokens(token("hob", token_ids::TREASURE), 2),
        )
        .with_text("Whenever a Dwarf you control deals combat damage to a player or battle, create two Treasure tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{10}")],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::DoubleStrike,
            ),
        )
        .with_text("{10}: Creatures you control gain double strike until end of turn."),
    )
}
