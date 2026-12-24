use crate::ids::MAELSTROM_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Maelstrom Archangel: Flying
// Whenever this creature deals combat damage to a player, you may cast a spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAELSTROM_ARCHANGEL,
        "Maelstrom Archangel",
        "{W}{U}{B}{R}{G}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::cast_any_number(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_up_to(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may cast a spell from your hand without paying its mana cost."),
    )
}
