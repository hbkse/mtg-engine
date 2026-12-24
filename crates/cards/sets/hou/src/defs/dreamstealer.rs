use crate::ids::DREAMSTEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Menace
// Whenever this creature deals combat damage to a player, that player discards that many cards.
// Eternalize {4}{B}{B} ({4}{B}{B}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSTEALER,
        "Dreamstealer",
        "{2}{B}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    // "that many" is the damage.
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Discard {
                player: PlayerRef::Triggering,
                count: Some(Amount::EventAmount),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards that many cards."),
    )
    .with_ability(Ability::eternalize("{4}{B}{B}"))
}
