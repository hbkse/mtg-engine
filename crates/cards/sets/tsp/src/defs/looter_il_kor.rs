use crate::helpers::*;
use crate::ids::LOOTER_IL_KOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Looter il-Kor: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature deals damage to an opponent, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOTER_IL_KOR,
        "Looter il-Kor",
        "{1}{U}",
        &["Kor", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            loot(),
        )
        .with_text(
            "Whenever this creature deals damage to an opponent, draw a card, then discard a card.",
        ),
    )
}
