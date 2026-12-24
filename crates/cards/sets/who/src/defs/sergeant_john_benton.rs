use crate::ids::SERGEANT_JOHN_BENTON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Sergeant John Benton: Trample, haste
// Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that player each draw that many cards.
pub fn card() -> CardDefinition {
    let draws = |player| Effect::DrawCards {
        player,
        count: Amount::EventAmount,
    };
    CardDefinition::creature(
        SERGEANT_JOHN_BENTON,
        "Sergeant John Benton",
        "{1}{G}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                draws(PlayerRef::Controller),
                draws(PlayerRef::Triggering),
            ]),
        )
        .with_text("Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that player each draw that many cards."),
    )
}
