use crate::ids::SKYWAY_ROBBER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skyway Robber: Flying
// Escape—{3}{U}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with "Whenever this creature deals combat damage to a player, you may cast an artifact, instant, or sorcery spell from among cards exiled with this creature without paying its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWAY_ROBBER,
        "Skyway Robber",
        "{3}{U}",
        &["Bird", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::escape("{3}{U}", 5))
    .with_ability(Ability::escapes_with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            // The cards exiled for the escape cost it escaped with (607.2).
            Effect::cast_any_number(
                Objects::Matching(ObjectFilter::exiled_with_escape()),
                true,
            )
            .casting_spells(ObjectFilter::spell().any_type(&[
                CardType::Artifact,
                CardType::Instant,
                CardType::Sorcery,
            ]))
            .cast_up_to(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may cast an artifact, instant, or sorcery spell from among cards exiled with this creature without paying its mana cost."),
    ))
}
