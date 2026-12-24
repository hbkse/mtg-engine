use crate::ids::SELENIA_THE_CURSED_HEART;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Selenia, the Cursed Heart: Flying, lifelink
// If you would gain life, you gain twice that much life instead.
// When Selenia dies, create a legendary black Aura Curse enchantment token named Selenia's Curse attached to target opponent. The token has enchant player and "If enchanted player would lose life, they lose twice that much life instead."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELENIA_THE_CURSED_HEART,
        "Selenia, the Cursed Heart",
        "{4}{W}{B}",
        &["Angel", "Warrior"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            // Rule 303.4i: it isn't created if it can't enchant them.
            Effect::create_tokens(selenias_curse(), 1).attached_to_player(PlayerRef::Target(0)),
        )
        .with_text("When Selenia dies, create a legendary black Aura Curse enchantment token named Selenia's Curse attached to target opponent. The token has enchant player and \"If enchanted player would lose life, they lose twice that much life instead.\""),
    )
}

/// Selenia's Curse: a legendary black Aura Curse enchantment token with
/// "Enchant player" and "If enchanted player would lose life, they lose
/// twice that much life instead."
fn selenias_curse() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Selenia's Curse", &["Aura", "Curse"]);
    token.types = vec![CardType::Enchantment];
    token.colors = vec![Color::Black];
    token
        .legendary()
        .with_ability(Ability::EnchantPlayer(ControllerFilter::Any))
        // Rule 120.3a: damage to a player causes that much life loss.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_lost(Who::EnchantedPlayer),
            instead: Instead::Double,
        }))
}
